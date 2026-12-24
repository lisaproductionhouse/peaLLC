//! VIEW GỐC của ứng dụng.
//!
//! `AppRoot` chỉ làm ba việc: giữ `AppState`, nhận `UiEvent` qua `dispatch`, và ghép các
//! khối giao diện trong `ui/` thành bố cục:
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

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;

use crate::backend::{self, Backend, MockBackend};
use crate::controller::Controller;
use crate::events::UiEvent;
use crate::settings;
use crate::shortcuts;
use crate::state::{AppState, StatusMessage, Tone};
use crate::theme::Palette;
use crate::ui;
use crate::ui::cleanup::CleanupInputs;
use crate::ui::convert::ConvertInputs;

/// Nhịp của bộ đếm thời gian giả lập tiến trình chuyển đổi (mỗi nhịp xử lý một file).
const TICK_MS: u64 = 40;

/// Nhịp của bộ đếm thời gian làm các thông báo nổi tự biến mất.
const TOAST_TICK_MS: u64 = 250;

pub struct AppRoot {
    state: AppState,
    controller: Controller,
    /// Bộ đệm soạn thảo của các ô nhập số (chỉ thuộc về giao diện). Giá trị chuẩn nằm ở
    /// `state.convert`.
    convert_inputs: ConvertInputs,
    /// Ô tìm kiếm trong danh sách clip thừa (cũng chỉ là bộ đệm soạn thảo của giao diện).
    cleanup_inputs: CleanupInputs,
    /// Giữ các đăng ký lắng nghe ô nhập; thả đi là ngừng nhận sự kiện.
    _subscriptions: Vec<Subscription>,
    /// Vòng lặp nhịp thời gian của lần chuyển đổi đang chạy; thả đi (đặt `None`) là hủy vòng lặp.
    ticker: Option<Task<()>>,
    /// Như `ticker` nhưng cho lần quét thư mục của trang Dọn dẹp clip.
    scan_ticker: Option<Task<()>>,
    /// Như `ticker` nhưng cho việc di chuyển file vào `_ChuaSuDung`.
    move_ticker: Option<Task<()>>,
    /// Vòng lặp làm thông báo nổi tự biến mất; chỉ chạy khi còn thông báo.
    toast_ticker: Option<Task<()>>,
    toast_active: bool,
    /// Bản chữ của thiết lập đã ghi ra đĩa gần nhất, để chỉ ghi lại khi có thay đổi.
    saved_settings: String,
}

impl AppRoot {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // ┌─ BACKEND ─ ĐIỂM DUY NHẤT cần đổi khi nối backend thật ────────────────┐
        // │ Thay MockBackend bằng struct implement trait `Backend` của bạn.        │
        let service: Arc<dyn Backend> = Arc::new(MockBackend::new());
        // └─────────────────────────────────────────────────────────────────────────┘

        let controller = Controller::new(service);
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
            convert_inputs,
            cleanup_inputs,
            _subscriptions: subscriptions,
            ticker: None,
            scan_ticker: None,
            move_ticker: None,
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
            UiEvent::PickTimelines => {
                // OS-HOOK: hiện đang MOCK (thêm vài file mẫu). Bản thật: mở hộp thoại chọn
                // file của hệ điều hành (GPUI: `App::prompt_for_paths`), khi người dùng chọn
                // xong thì gọi `self.dispatch(UiEvent::DropPaths(paths), cx)`.
                let paths = backend::mock::pick_timeline_files();
                self.controller
                    .handle(&mut self.state, UiEvent::DropPaths(paths));
            }
            UiEvent::PickOutputDir => {
                // OS-HOOK: hiện đang MOCK (chọn thư mục mẫu). Bản thật: hộp thoại chọn thư mục
                // (`App::prompt_for_paths` với `directories: true`), xong thì gọi
                // `self.dispatch(UiEvent::SetOutputDir(Some(dir)), cx)`.
                if let Some(dir) = backend::mock::pick_output_dir() {
                    self.controller
                        .handle(&mut self.state, UiEvent::SetOutputDir(Some(dir)));
                }
            }
            UiEvent::PickScanFolder => {
                // OS-HOOK: hiện đang MOCK (chọn thư mục footage mẫu). Bản thật: hộp thoại chọn
                // thư mục (`App::prompt_for_paths` với `directories: true`, `multiple: true`), xong
                // thì gọi `self.dispatch(UiEvent::AddScanFolders(dirs), cx)`.
                if let Some(dir) = backend::mock::pick_scan_folder() {
                    self.controller
                        .handle(&mut self.state, UiEvent::AddScanFolders(vec![dir]));
                }
            }
            UiEvent::StartScan => {
                self.controller.handle(&mut self.state, UiEvent::StartScan);
                if self.state.scan.is_running() {
                    self.start_scan_ticker(cx);
                }
            }
            UiEvent::CancelScan => {
                self.controller.handle(&mut self.state, UiEvent::CancelScan);
                self.scan_ticker = None;
            }
            UiEvent::ConfirmMove => {
                self.controller.handle(&mut self.state, UiEvent::ConfirmMove);
                if self.state.move_run.is_running() {
                    self.start_move_ticker(cx);
                }
            }
            UiEvent::CancelMove => {
                self.controller.handle(&mut self.state, UiEvent::CancelMove);
                self.move_ticker = None;
            }
            UiEvent::StartConvert => {
                self.controller.handle(&mut self.state, UiEvent::StartConvert);
                if self.state.run.is_running() {
                    self.start_ticker(cx);
                }
            }
            UiEvent::CancelConvert => {
                self.controller
                    .handle(&mut self.state, UiEvent::CancelConvert);
                // Thả `Task` là hủy vòng lặp nhịp thời gian.
                self.ticker = None;
            }
            other => self.controller.handle(&mut self.state, other),
        }
        cx.notify();
        self.persist_settings();
        self.sync_toast_ticker(cx);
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

    /// MOCK: mô phỏng việc xuất file kéo dài bằng một vòng lặp nhịp thời gian. Bản thật: chạy
    /// việc ghi file ở tác vụ nền (`cx.background_spawn`) rồi phát `UiEvent` báo từng file xong,
    /// khi đó không cần vòng lặp này nữa.
    fn start_ticker(&mut self, cx: &mut Context<Self>) {
        self.ticker = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(TICK_MS))
                    .await;

                // `update` báo lỗi khi cửa sổ đã đóng; coi như hết việc.
                let keep_going = this
                    .update(cx, |root, cx| root.tick_convert(cx))
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
    }

    /// MOCK: như `start_ticker` nhưng cho việc quét thư mục. Bản thật: duyệt đĩa ở tác vụ nền
    /// rồi phát `UiEvent` báo tiến độ.
    fn start_scan_ticker(&mut self, cx: &mut Context<Self>) {
        self.scan_ticker = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(TICK_MS))
                    .await;

                let keep_going = this
                    .update(cx, |root, cx| root.tick_scan(cx))
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
    }

    /// MOCK: như `start_ticker` nhưng cho việc di chuyển file. Bản thật: chuyển file ở tác vụ nền
    /// rồi phát `UiEvent` báo tiến độ.
    fn start_move_ticker(&mut self, cx: &mut Context<Self>) {
        self.move_ticker = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(TICK_MS))
                    .await;

                let keep_going = this
                    .update(cx, |root, cx| root.tick_move(cx))
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
    }

    /// Một nhịp di chuyển: chuyển thêm một đợt clip. Trả về `true` nếu còn việc để làm tiếp.
    fn tick_move(&mut self, cx: &mut Context<Self>) -> bool {
        self.controller.handle(&mut self.state, UiEvent::MoveTick);
        cx.notify();
        self.sync_toast_ticker(cx);
        self.state.move_run.is_running()
    }

    /// Một nhịp quét: đối chiếu thêm một đợt file. Trả về `true` nếu còn việc để làm tiếp.
    fn tick_scan(&mut self, cx: &mut Context<Self>) -> bool {
        self.controller.handle(&mut self.state, UiEvent::ScanTick);
        cx.notify();
        self.sync_toast_ticker(cx);
        self.state.scan.is_running()
    }

    /// Một nhịp: xử lý thêm một file. Trả về `true` nếu còn việc để làm tiếp.
    fn tick_convert(&mut self, cx: &mut Context<Self>) -> bool {
        self.controller
            .handle(&mut self.state, UiEvent::ConvertTick);
        cx.notify();
        self.sync_toast_ticker(cx);
        self.state.run.is_running()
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
