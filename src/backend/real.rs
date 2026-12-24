//! KHUNG SƯỜN của backend thật. CHƯA được nối: `AppRoot::new` vẫn dùng `MockBackend`.
//!
//! Cách nối:
//! 1. Cài đặt từng hàm bên dưới (mỗi hàm ghi rõ việc cần làm và quy tắc an toàn).
//! 2. Đổi đúng một dòng trong `AppRoot::new` (app.rs): `MockBackend::new()` thành `RealBackend::new()`.
//! Giao diện, kế hoạch xuất (`plan.rs`) và logic dọn dẹp (`cleanup.rs`) không phải sửa.
//!
//! Hiện mọi hàm chỉ trả về kết quả "chưa cài đặt" và tuyệt đối không đụng vào đĩa, nên có thể
//! thử chuyển sang `RealBackend` mà không có rủi ro gì.
//!
//! Gợi ý thư viện: `quick-xml` để đọc XML, `zip` cho file `.drp`, `walkdir` để duyệt thư mục,
//! `serde_json` để ghi file `.llc`. Việc nặng nên chạy ở tác vụ nền (`cx.background_spawn`) rồi phát
//! `UiEvent` báo tiến độ, thay cho vòng lặp nhịp thời gian giả lập trong app.rs.

use std::path::Path;

use super::{Backend, ExportOutcome, MoveOutcome, TimelineInspection};
use crate::state::{ExportJob, MediaFile, MoveJob};

#[allow(dead_code)]
pub struct RealBackend;

#[allow(dead_code)]
impl RealBackend {
    pub fn new() -> Self {
        Self
    }
}

impl Backend for RealBackend {
    /// Việc cần làm: đọc file timeline theo đuôi `.xml` (FCP7 XML), `.fcpxml` (Final Cut Pro X),
    /// `.drp` (project của Resolve, thực chất là file nén). Với mỗi file media được dùng, trả về
    /// một `ClipFacts` gồm: đường dẫn trong XML, file đó có tồn tại không, dung lượng, tổng thời
    /// lượng và các đoạn được dùng (đổi ra giây từ khung hình và timebase). Không đúng định dạng
    /// thì trả `Invalid` kèm lý do tiếng Việt ngắn gọn. Việc gộp đoạn của cùng một file qua nhiều
    /// timeline do `plan::merged_clips` lo, ở đây chỉ cần trả đủ dữ kiện của từng timeline.
    fn inspect_timeline(&self, _path: &Path) -> TimelineInspection {
        TimelineInspection::Invalid {
            reason: "Backend thật chưa cài đặt đọc timeline".to_string(),
        }
    }

    /// Việc cần làm: ghi file project của LosslessCut tại `job.output` với các đoạn
    /// `job.segments` (giây). Hãy đối chiếu định dạng và quy ước tên với bản LosslessCut bạn dùng
    /// (xem `plan::llc_file_name`). Nếu `job.output` đã tồn tại thì vẫn ghi nhưng trả `Overwrote`
    /// để giao diện báo cảnh báo ghi đè. Không ghi được thì trả `Failed` kèm lý do.
    fn export_llc(&self, _job: &ExportJob) -> ExportOutcome {
        ExportOutcome::Failed("Backend thật chưa cài đặt ghi file .llc".to_string())
    }

    /// Việc cần làm: duyệt `folder` và mọi thư mục con, bỏ qua thư mục `_ChuaSuDung`
    /// (`cleanup::HOLDING_DIR`), trả mỗi file video/audio thành một `MediaFile`. File đi kèm
    /// (sidecar như `.xml`, `.thm`, `.xmp`, `.srt`) là file cùng thư mục và cùng tên gốc với clip
    /// (có thể kèm hậu tố kiểu `M01`); gắn chúng vào `MediaFile::sidecars` của clip chính chứ không
    /// liệt kê như clip riêng. Không đọc được thư mục nào thì bỏ qua thư mục đó.
    fn list_media(&self, _folder: &Path) -> Vec<MediaFile> {
        Vec::new()
    }

    /// Việc cần làm: chuyển từng `MoveItem` của `job.items` (clip chính rồi các file đi kèm) từ
    /// `from` sang `to`, tạo thư mục cha của `to` nếu chưa có.
    ///
    /// QUY TẮC AN TOÀN, bắt buộc:
    /// - Không bao giờ xóa file của người dùng.
    /// - Ưu tiên `std::fs::rename`. Khác ổ đĩa thì sao chép, kiểm tra bản sao đủ dung lượng, rồi mới
    ///   bỏ bản gốc.
    /// - Nếu `to` đã tồn tại thì đổi tên đích (ví dụ thêm hậu tố), tuyệt đối không ghi đè.
    /// - Chỉ trả `Moved` khi TẤT CẢ file của clip đã chuyển xong; nếu một file lỗi giữa chừng thì
    ///   trả lại các file đã chuyển về chỗ cũ rồi trả `Failed`.
    fn move_to_holding(&self, _job: &MoveJob) -> MoveOutcome {
        MoveOutcome::Failed("Backend thật chưa cài đặt di chuyển file".to_string())
    }
}
