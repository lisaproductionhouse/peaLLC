//! ĐIỂM GHÉP BACKEND.
//!
//! Giao diện và `Controller` chỉ nói chuyện với backend qua trait `Backend`.
//! Khi viết logic thật: tạo một struct mới implement `Backend` (ví dụ `RealBackend`),
//! rồi đổi đúng một dòng trong `AppRoot::new` (app.rs). Không phải sửa giao diện.
//!
//! Các chặng sau sẽ thêm method vào trait này (quét thư mục, di chuyển file vào khu vực
//! chờ xóa...). Method nặng nên chạy nền và báo tiến trình về `AppState` qua `UiEvent`.

use std::path::Path;

use crate::state::{ClipFacts, ExportJob};

pub mod mock;

pub use mock::MockBackend;

/// Kết quả kiểm tra một file timeline.
#[derive(Clone, Debug)]
pub enum TimelineInspection {
    /// File hợp lệ, kèm dữ kiện của mọi clip tìm thấy trong timeline.
    Valid { clips: Vec<ClipFacts> },
    /// File không dùng được; `reason` là một dòng tiếng Việt hiển thị cho người dùng.
    Invalid { reason: String },
}

/// Kết quả ghi một file `.llc`.
#[derive(Clone, Debug)]
pub enum ExportOutcome {
    /// Đã tạo file mới.
    Created,
    /// Đã tạo nhưng ghi đè lên một file `.llc` cũ (giao diện sẽ hiện cảnh báo).
    Overwrote,
    /// Không ghi được; lý do là một dòng tiếng Việt.
    Failed(String),
}

pub trait Backend: Send + Sync {
    /// `true` nếu đang chạy dữ liệu giả lập (giao diện sẽ hiện nhãn "Giả lập").
    fn is_mock(&self) -> bool {
        false
    }

    /// BACKEND (Chặng 1): mở và kiểm tra một file timeline (FCP7 XML, FCPXML, DRP).
    ///
    /// Bản thật cần: đọc file, xác nhận đúng định dạng, rồi trả về `ClipFacts` của từng clip:
    /// các đoạn được dùng trên timeline (đã gộp dữ liệu), dung lượng và thời lượng file gốc,
    /// và file gốc có tồn tại trên ổ cứng hay không.
    fn inspect_timeline(&self, path: &Path) -> TimelineInspection;

    /// BACKEND (Chặng 3): ghi một file `.llc` theo `job`.
    ///
    /// Bản thật ghi JSON của LosslessCut tại `job.output` với các đoạn `job.segments`, và báo
    /// `Overwrote` nếu file đã tồn tại. Việc nặng nên chạy nền; ở bản giả lập mỗi lần gọi là
    /// một "tick" của bộ đếm thời gian trong `AppRoot`.
    fn export_llc(&self, job: &ExportJob) -> ExportOutcome;
}
