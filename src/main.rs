//! peaLLC: điểm khởi động ứng dụng.
//!
//! Luồng dữ liệu một chiều, để dễ nối backend thật về sau:
//!
//! ```text
//! thao tác người dùng ─▶ UiEvent ─▶ AppRoot::dispatch ─▶ Controller::handle
//!                                                          ├─▶ Backend (trait)   ← nối backend thật ở đây
//!                                                          └─▶ AppState (cập nhật)
//! AppRoot::render đọc AppState ─▶ ui::* dựng giao diện
//! ```
//!
//! Nhãn dùng trong mã nguồn:
//! - `BACKEND`: chỗ sẽ gọi logic thật (đọc XML, quét thư mục, ghi file...).
//! - `OS-HOOK`: chỗ cần hộp thoại hoặc tính năng của hệ điều hành.
//! - `MOCK`: dữ liệu giả lập, xóa khi đã có backend thật.
//! - `STAGE`: giao diện tạm của chặng chưa làm.

mod app;
mod backend;
mod controller;
mod events;
mod state;
mod theme;
mod ui;

use gpui_kit::*;

fn main() {
    gpui_kit::application()
        // Bộ icon mặc định mà các component của GPUI Kit tự vẽ (Input, Checkbox, Dialog...).
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            // Bắt buộc gọi trước khi dùng bất kỳ component nào.
            gpui_kit::init(cx);
            // Chủ đề tối riêng của peaLLC (xem theme.rs).
            theme::install(cx);

            let bounds = Bounds::centered(None, size(px(1200.), px(780.)), cx);
            let mut options = WindowOptions::default();
            options.window_bounds = Some(WindowBounds::Windowed(bounds));
            options.window_min_size = Some(size(px(1000.), px(640.)));

            // Cửa sổ mở bất đồng bộ: phải detach, nếu không tác vụ bị hủy và sẽ không có cửa sổ nào.
            gpui_kit::open_window(options, cx, |window, cx| {
                window.set_window_title("peaLLC");
                cx.new(|_| app::AppRoot::new())
            })
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
