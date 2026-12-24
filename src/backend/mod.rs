//! ĐIỂM GHÉP BACKEND.
//!
//! Giao diện và `Controller` chỉ nói chuyện với backend qua trait `Backend`.
//! Khi viết logic thật: tạo một struct mới implement `Backend` (ví dụ `RealBackend`),
//! rồi đổi đúng một dòng trong `AppRoot::new` (app.rs). Không phải sửa giao diện.
//!
//! Các chặng sau sẽ thêm method vào trait này (quét thư mục, di chuyển file vào khu vực
//! chờ xóa...). Method nặng nên chạy nền và báo tiến trình về `AppState` qua `UiEvent`.

use std::path::Path;

use crate::state::{ClipFacts, ExportJob, MediaFile, MoveJob};

pub mod mock;
// Khung sườn cho backend thật, chưa được nối (xem real.rs).
#[allow(dead_code)]
pub mod real;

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

/// Kết quả chuyển một clip cùng các file đi kèm vào thư mục chờ xóa.
#[derive(Clone, Debug)]
pub enum MoveOutcome {
    Moved,
    /// Không chuyển được; lý do là một dòng tiếng Việt.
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

    /// BACKEND (Chặng 4): liệt kê mọi file media (kể cả trong thư mục con) của một thư mục,
    /// kèm các file đi kèm (sidecar) của từng clip như `.xml`, `.thm`, `.xmp`, `.srt`.
    ///
    /// Bản thật cần bỏ qua thư mục `_ChuaSuDung` (file đã dọn từ trước) và nên chạy nền vì
    /// duyệt ổ đĩa lớn có thể mất nhiều giây.
    fn list_media(&self, folder: &Path) -> Vec<MediaFile>;

    /// BACKEND (Chặng 5): chuyển clip và các file đi kèm của nó (`job.items`) vào thư mục
    /// `_ChuaSuDung`, tạo thư mục đích nếu chưa có.
    ///
    /// TUYỆT ĐỐI KHÔNG xóa file. Bản thật nên dùng đổi tên (rename); nếu khác ổ đĩa thì sao chép
    /// rồi chỉ xóa bản gốc sau khi đã kiểm tra bản sao đủ dung lượng. Nếu file đích đã tồn tại
    /// (lần dọn trước) thì đổi tên đích thay vì ghi đè. Một clip chỉ được coi là đã chuyển khi
    /// TẤT CẢ các file của nó đã chuyển xong.
    fn move_to_holding(&self, job: &MoveJob) -> MoveOutcome;

    /// `path` có phải một thư mục không? Dùng khi người dùng thả thứ gì đó vào cửa sổ.
    fn is_directory(&self, path: &Path) -> bool {
        path.is_dir()
    }
}
