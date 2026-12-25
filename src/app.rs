//! VIEW GỐC của ứng dụng.
//!
//! `AppRoot` chỉ làm bốn việc: giữ `AppState`, nhận `UiEvent` qua `dispatch`, chạy việc nặng
//! (`Effect`) ở luồng nền, và ghép các khối giao diện trong `ui/` thành bố cục:
//!
//! ```text
//! ┌──────────────┬─────────────────────────────────────────────┐
//! │ Cột nguồn    │ Không gian làm việc (theo trang đang chọn)   │
//! │ Timeline XML │                                             │
//! │ (dùng chung) │                                             │
//! ├──────────────┴─────────────────────────────────────────────┤
//! │ trạng thái            [ Chuyển đổi LLC ][ Dọn dẹp ]  v0.6.0│
//! └────────────────────────────────────────────────────────────┘
//! ```

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;

use crate::backend::{Backend, RealBackend};
use crate::controller::Controller;
use crate::effects::{self, Effect};
use crate::events::UiEvent;
use crate::settings;
use crate::shortcuts;
use crate::state::{AppState, StatusMessage, Tone};
use crate::theme::Palette;
use crate::ui;
use crate::ui::cleanup::CleanupInputs;
use crate::ui::convert::ConvertInputs;

/// Nhịp của bộ đếm thời gian làm các thông báo nổi tự biến mất.
const TOAST_TICK_MS: u64 = 250;

pub struct AppRoot {
    state: AppState,
    controller: Controller,
    /// Backend dùng chung với các tác vụ nền.
    backend: Arc<dyn Backend>,
    /// Bộ đệm soạn thảo của các ô nhập số (chỉ thuộc về giao diện). Giá trị chuẩn nằm ở
    /// `state.convert`.
    convert_inputs: ConvertInputs,
    /// Ô tìm kiếm trong danh sách clip thừa (cũng chỉ là bộ đệm soạn thảo của giao diện).
    cleanup_inputs: CleanupInputs,
    /// Giữ các đăng ký lắng nghe ô nhập; thả đi là ngừng nhận sự kiện.
    _subscriptions: Vec<Subscription>,
    /// Vòng lặp làm thông báo nổi tự biến mất; chỉ chạy khi còn thông báo.
    toast_ticker: Option<Task<()>>,
    toast_active: bool,
    /// Bản chữ của thiết lập đã ghi ra đĩa gần nhất, để chỉ ghi lại khi có thay đổi.
    saved_settings: String,
}

impl AppRoot {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let backend: Arc<dyn Backend> = Arc::new(RealBackend::new());
        let controller = Controller::new(backend.clone());
        let mut state = AppState::new(controller.is_mock());

        // Khôi phục thiết lập lần trước (khoảng an toàn, bộ lọc, nơi lưu). Danh sách timeline và thư
        // mục footage thuộc về từng dự án nên luôn bắt đầu trống.
        let (saved, restored) = settings::load();
        state.convert = saved;
        if restored {
            state.status = StatusMessage::new(Tone::Info, "Đã khôi phục thiết lập lần trước");
        }
        let saved_settings = settings::encode(&state.convert);

        let (convert_inputs, mut subscriptions) = ConvertInputs::new(&state.convert, window, cx);
        let (cleanup_inputs, cleanup_subscriptions) = CleanupInputs::new(window, cx);
        subscriptions.extend(cleanup_subscriptions);
        shortcuts::register(cx);

        Self {
            state,
            controller,
            backend,
            convert_inputs,
            cleanup_inputs,
            _subscriptions: subscriptions,
            toast_ticker: None,
            toast_active: false,
            saved_settings,
        }
    }

    /// Cho các khối giao diện đọc trạng thái (ví dụ danh sách ảo hóa, nơi bộ dựng dòng chạy sau
    /// khi `render` đã trả về).
    pub(crate) fn state(&self) -> &AppState {
        &self.state
    }

    /// Cổng vào duy nhất của mọi tương tác: giao diện gọi hàm này (qua `ui::send` / `ui::emit`),
    /// còn việc xử lý nằm ở `Controller`.
    pub fn dispatch(&mut self, event: UiEvent, cx: &mut Context<Self>) {
        match event {
            // Ba sự kiện này cần hộp thoại của hệ điều hành; kết quả quay lại `dispatch`.
            UiEvent::PickTimelines => self.pick_paths(
                PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: true,
                    prompt: None,
                },
                |paths| Some(UiEvent::DropPaths(paths)),
                cx,
            ),
            UiEvent::PickOutputDir => self.pick_paths(
                PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: false,
                    prompt: None,
                },
                |paths| {
                    paths
                        .into_iter()
                        .next()
                        .map(|dir| UiEvent::SetOutputDir(Some(dir)))
                },
                cx,
            ),
            UiEvent::PickScanFolder => self.pick_paths(
                PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: true,
                    prompt: None,
                },
                |paths| Some(UiEvent::AddScanFolders(paths)),
                cx,
            ),
            other => {
                let effects = self.controller.handle(&mut self.state, other);
                self.run_effects(effects, cx);
            }
        }
        cx.notify();
        self.persist_settings();
        self.sync_toast_ticker(cx);
    }

    /// Mở hộp thoại chọn file/thư mục; người dùng chọn xong thì phát sự kiện tương ứng.
    fn pick_paths(
        &mut self,
        options: PathPromptOptions,
        to_event: fn(Vec<PathBuf>) -> Option<UiEvent>,
        cx: &mut Context<Self>,
    ) {
        let receiver = cx.prompt_for_paths(options);
        cx.spawn(async move |this, cx| {
            let event = match receiver.await {
                Ok(Ok(Some(paths))) => to_event(paths),
                // Người dùng đóng hộp thoại.
                Ok(Ok(None)) | Err(_) => None,
                Ok(Err(error)) => Some(UiEvent::DialogFailed(error.to_string())),
            };
            if let Some(event) = event {
                // Lỗi ở đây nghĩa là cửa sổ đã đóng.
                this.update(cx, |root, cx| root.dispatch(event, cx)).ok();
            }
        })
        .detach();
    }

    /// Chạy việc nặng ở luồng nền; kết quả quay lại `dispatch` dưới dạng `UiEvent`.
    fn run_effects(&mut self, effects: Vec<Effect>, cx: &mut Context<Self>) {
        for effect in effects {
            if let Effect::OpenFolder(dir) = &effect {
                cx.open_with_system(dir);
                continue;
            }

            let backend = self.backend.clone();
            let work = cx
                .background_executor()
                .spawn(async move { effects::perform(effect, backend.as_ref()) });
            cx.spawn(async move |this, cx| {
                if let Some(event) = work.await {
                    this.update(cx, |root, cx| root.dispatch(event, cx)).ok();
                }
            })
            .detach();
        }
    }

    /// Ghi thiết lập ra đĩa nếu chúng vừa đổi. Việc ghi chỉ là một file chữ nhỏ.
    fn persist_settings(&mut self) {
        let text = settings::encode(&self.state.convert);
        if text != self.saved_settings {
            settings::save(&text);
            self.saved_settings = text;
        }
    }

    /// Bật vòng lặp làm thông báo nổi tự biến mất khi có thông báo mới.
    fn sync_toast_ticker(&mut self, cx: &mut Context<Self>) {
        if self.state.toasts.is_empty() || self.toast_active {
            return;
        }

        self.toast_active = true;
        self.toast_ticker = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(TOAST_TICK_MS))
                    .await;

                let keep_going = this
                    .update(cx, |root, cx| root.tick_toasts(cx))
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
    }

    /// Một nhịp: giảm thời gian sống của các thông báo nổi. Trả về `true` nếu còn thông báo.
    fn tick_toasts(&mut self, cx: &mut Context<Self>) -> bool {
        self.controller.handle(&mut self.state, UiEvent::ToastTick);
        cx.notify();

        let alive = !self.state.toasts.is_empty();
        if !alive {
            self.toast_active = false;
        }
        alive
    }
}

impl Render for AppRoot {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::dark();

        // Thả file vào BẤT KỲ đâu trong cửa sổ đều được nạp (khung thả file ở cột trái
        // chỉ là chỗ hiện hiệu ứng khi kéo file qua).
        let on_drop = cx.listener(|this, paths: &ExternalPaths, _window, cx| {
            this.dispatch(UiEvent::DropPaths(paths.paths().to_vec()), cx);
        });

        v_flex()
            .id("app-root")
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(p.bg)
            .text_color(p.text)
            .text_size(px(13.))
            // Giãn dòng gọn (mặc định của GPUI là ~1.618); vẫn đủ chỗ cho dấu tiếng Việt chồng nhau.
            .line_height(relative(1.35))
            .on_drop::<ExternalPaths>(on_drop)
            .child(
                h_flex()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(ui::source_panel::render(&self.state, &p, cx))
                    .child(ui::workspace::render(
                        &self.state,
                        &self.convert_inputs,
                        &self.cleanup_inputs,
                        &p,
                        cx,
                    )),
            )
            .child(ui::page_bar::render(&self.state, &p, cx))
            // Vẽ sau cùng để nổi lên trên mọi thứ khác.
            .child(ui::toasts::render(&self.state, &p, cx))
    }
}
