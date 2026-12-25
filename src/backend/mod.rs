//! ĐIỂM GHÉP BACKEND.
//!
//! Giao diện và `Controller` chỉ nói chuyện với backend qua trait `Backend`; bản cài đặt là
//! `RealBackend` (real.rs). Các method nặng được gọi ở luồng nền (xem `effects.rs`) và kết quả
//! quay về `AppState` qua `UiEvent`.

use std::path::{Path, PathBuf};

use crate::state::{ClipFacts, ExportJob, LogLine, MediaFile, MoveJob};

pub mod real;

pub use real::RealBackend;

/// Kết quả kiểm tra một file timeline.
#[derive(Clone, Debug)]
pub enum TimelineInspection {
    /// File hợp lệ, kèm dữ kiện của mọi clip tìm thấy trong timeline.
    Valid {
        clips: Vec<ClipFacts>,
        /// Mọi file media được khai báo trong timeline (kể cả audio, timeline lồng): trang Dọn
        /// dẹp coi chúng là đã dùng.
        referenced: Vec<PathBuf>,
        /// Cảnh báo và ghi chú khi đọc file, hiện trong nhật ký chuyển đổi.
        notes: Vec<LogLine>,
    },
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

    /// Mở và kiểm tra một file timeline, trả về `ClipFacts` của từng clip được dùng: các đoạn
    /// trên timeline, dung lượng và thời lượng file gốc, và file gốc có tồn tại hay không.
    fn inspect_timeline(&self, path: &Path) -> TimelineInspection;

    /// Ghi file `.llc` của LosslessCut tại `job.output` với các đoạn `job.segments`; báo
    /// `Overwrote` nếu file đã tồn tại.
    fn export_llc(&self, job: &ExportJob) -> ExportOutcome;

    /// Liệt kê mọi file (video, audio, ảnh và file khác, kể cả trong thư mục con) của một thư mục,
    /// kèm file đi kèm (sidecar, `.llc`) của từng clip. Bỏ qua thư mục `_ChuaSuDung`.
    fn list_media(&self, folder: &Path) -> Vec<MediaFile>;

    /// Chuyển clip và các file đi kèm (`job.items`) vào thư mục `_ChuaSuDung`.
    ///
    /// TUYỆT ĐỐI KHÔNG xóa file và không ghi đè (đích đã có thì đổi tên đích). Một clip chỉ được
    /// coi là đã chuyển khi TẤT CẢ các file của nó đã chuyển xong.
    fn move_to_holding(&self, job: &MoveJob) -> MoveOutcome;

    /// `path` có phải một thư mục không? Dùng khi người dùng thả thứ gì đó vào cửa sổ.
    fn is_directory(&self, path: &Path) -> bool {
        path.is_dir()
    }
}
