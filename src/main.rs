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
mod cleanup;
mod controller;
mod events;
mod paths;
mod plan;
mod settings;
mod shortcuts;
mod state;
mod theme;
mod ui;

use gpui_kit::*;

/// Kích thước cửa sổ mặc định (tiêu chuẩn) và nhỏ nhất, tính bằng điểm ảnh logic.
/// Toàn bộ bố cục được căn để vừa vặn với 960x640.
const WINDOW_WIDTH: f32 = 960.0;
const WINDOW_HEIGHT: f32 = 640.0;
const WINDOW_MIN_WIDTH: f32 = 900.0;
const WINDOW_MIN_HEIGHT: f32 = 600.0;

fn main() {
    gpui_kit::application()
        // Bộ icon mặc định mà các component của GPUI Kit tự vẽ (Input, Checkbox, Dialog...).
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            // Bắt buộc gọi trước khi dùng bất kỳ component nào.
            gpui_kit::init(cx);
            // Chủ đề tối riêng của peaLLC (xem theme.rs).
            theme::install(cx);
            // Phím tắt toàn ứng dụng (xem shortcuts.rs).
            shortcuts::bind_keys(cx);

            let bounds = Bounds::centered(None, size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), cx);
            let mut options = WindowOptions::default();
            options.window_bounds = Some(WindowBounds::Windowed(bounds));
            options.window_min_size = Some(size(px(WINDOW_MIN_WIDTH), px(WINDOW_MIN_HEIGHT)));

            // Cửa sổ mở bất đồng bộ: phải detach, nếu không tác vụ bị hủy và sẽ không có cửa sổ nào.
            gpui_kit::open_window(options, cx, |window, cx| {
                window.set_window_title("peaLLC");
                cx.new(|cx| app::AppRoot::new(window, cx))
            })
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
