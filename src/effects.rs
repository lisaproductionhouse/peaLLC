//! VIỆC NẶNG CHẠY NỀN.
//!
//! `Controller` không tự đụng vào đĩa: nó trả về các `Effect`, `AppRoot` chạy chúng ở luồng nền
//! bằng `perform` rồi đưa kết quả trở lại `Controller` dưới dạng `UiEvent`. Rust thuần, không
//! dính GPUI, nên viết test được.

use std::path::PathBuf;

use crate::backend::Backend;
use crate::events::UiEvent;
use crate::state::{ExportJob, FolderId, MoveJob, TimelineId};

#[derive(Clone, Debug)]
pub enum Effect {
    /// Đọc một file timeline.
    InspectTimeline { id: TimelineId, path: PathBuf },
    /// Liệt kê file của một thư mục rà soát. `scan` là mã lần quét.
    ListFolder {
        scan: u64,
        folder: FolderId,
        path: PathBuf,
    },
    /// Ghi một file `.llc`.
    ExportLlc(ExportJob),
    /// Chuyển một clip cùng file đi kèm vào `_ChuaSuDung`.
    MoveClip(MoveJob),
    /// Mở thư mục bằng trình quản lý file (`AppRoot` làm, vì cần GPUI).
    OpenFolder(PathBuf),
}

/// Thực hiện một việc nặng và trả về sự kiện báo kết quả. Gọi ở luồng nền.
pub fn perform(effect: Effect, backend: &dyn Backend) -> Option<UiEvent> {
    match effect {
        Effect::InspectTimeline { id, path } => Some(UiEvent::TimelineInspected(
            id,
            backend.inspect_timeline(&path),
        )),
        Effect::ListFolder { scan, folder, path } => Some(UiEvent::FolderListed {
            scan,
            folder,
            files: backend.list_media(&path),
        }),
        Effect::ExportLlc(job) => {
            let outcome = backend.export_llc(&job);
            Some(UiEvent::LlcExported(job, outcome))
        }
        Effect::MoveClip(job) => {
            let outcome = backend.move_to_holding(&job);
            Some(UiEvent::ClipMoved(job, outcome))
        }
        Effect::OpenFolder(_) => None,
    }
}
