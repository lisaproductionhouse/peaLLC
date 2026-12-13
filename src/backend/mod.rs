//! ĐIỂM GHÉP BACKEND.
//!
//! Giao diện và `Controller` chỉ nói chuyện với backend qua trait `Backend`.
//! Khi viết logic thật: tạo một struct mới implement `Backend` (ví dụ `RealBackend`),
//! rồi đổi đúng một dòng trong `AppRoot::new` (app.rs). Không phải sửa giao diện.
//!
//! Các chặng sau sẽ thêm method vào trait này (xuất .llc, quét thư mục, di chuyển
//! file vào khu vực chờ xóa...). Method nặng nên chạy nền và báo tiến trình về `AppState`.

use std::path::Path;

pub mod mock;

pub use mock::MockBackend;

/// Kết quả kiểm tra một file timeline.
#[derive(Clone, Debug)]
pub enum TimelineInspection {
    /// File hợp lệ, kèm số clip tìm thấy.
    Valid { clip_count: u32 },
    /// File không dùng được; `reason` là một dòng tiếng Việt hiển thị cho người dùng.
    Invalid { reason: String },
}

pub trait Backend: Send + Sync {
    /// `true` nếu đang chạy dữ liệu giả lập (giao diện sẽ hiện nhãn "Giả lập").
    fn is_mock(&self) -> bool {
        false
    }

    /// BACKEND (Chặng 1): mở và kiểm tra một file timeline (FCP7 XML, FCPXML, DRP).
    ///
    /// Bản thật cần: đọc file, xác nhận đúng định dạng, đếm clip hợp lệ, và (về sau)
    /// giữ lại danh sách clip/đoạn dùng để Chặng 2-3 và Chặng 4-5 tái sử dụng.
    fn inspect_timeline(&self, path: &Path) -> TimelineInspection;
}
