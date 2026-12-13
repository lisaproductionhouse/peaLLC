//! VIEW GỐC của ứng dụng.
//!
//! `AppRoot` chỉ làm ba việc: giữ `AppState`, nhận `UiEvent` qua `dispatch`, và ghép các
//! khối giao diện trong `ui/` thành bố cục:
//!
//! ```text
//! ┌────────────────┬───────────────────────────────────────────┐
//! │ Cột nguồn      │ Không gian làm việc (theo trang đang chọn)│
//! │ Timeline XML   │                                           │
//! │ (dùng chung)   │                                           │
//! ├────────────────┴───────────────────────────────────────────┤
//! │ trạng thái            [ Chuyển đổi LLC ][ Dọn dẹp ]  v0.1.0│
//! └────────────────────────────────────────────────────────────┘
//! ```

use std::sync::Arc;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;

use crate::backend::{self, Backend, MockBackend};
use crate::controller::Controller;
use crate::events::UiEvent;
use crate::state::AppState;
use crate::theme::Palette;
use crate::ui;

pub struct AppRoot {
    state: AppState,
    controller: Controller,
}

impl AppRoot {
    pub fn new() -> Self {
        // ┌─ BACKEND ─ ĐIỂM DUY NHẤT cần đổi khi nối backend thật ────────────────┐
        // │ Thay MockBackend bằng struct implement trait `Backend` của bạn.        │
        let service: Arc<dyn Backend> = Arc::new(MockBackend::new());
        // └─────────────────────────────────────────────────────────────────────────┘

        let controller = Controller::new(service);
        let state = AppState::new(controller.is_mock());
        Self { state, controller }
    }

    /// Cổng vào duy nhất của mọi tương tác: giao diện gọi hàm này (qua `ui::send`),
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
            other => self.controller.handle(&mut self.state, other),
        }
        cx.notify();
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
            .size_full()
            .overflow_hidden()
            .bg(p.bg)
            .text_color(p.text)
            .text_size(px(13.))
            .on_drop::<ExternalPaths>(on_drop)
            .child(
                h_flex()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(ui::source_panel::render(&self.state, &p, cx))
                    .child(ui::workspace::render(&self.state, &p, cx)),
            )
            .child(ui::page_bar::render(&self.state, &p, cx))
    }
}
