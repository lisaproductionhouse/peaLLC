//! Backend thật: nối trait `Backend` với lõi xử lý trong `engine/`.
//! Mọi hàm ở đây đụng tới đĩa và được gọi từ luồng nền (xem `effects.rs`).

use std::path::Path;

use super::{Backend, ExportOutcome, MoveOutcome, TimelineInspection};
use crate::engine;
use crate::state::{ExportJob, MediaFile, MoveJob};

pub struct RealBackend;

impl RealBackend {
    pub fn new() -> Self {
        Self
    }
}

impl Backend for RealBackend {
    fn inspect_timeline(&self, path: &Path) -> TimelineInspection {
        engine::timeline::inspect(path)
    }

    fn export_llc(&self, job: &ExportJob) -> ExportOutcome {
        // Job có thư mục con: thư mục xuất vừa bị xóa thì tạo lại trước (một cấp, như mọi job),
        // rồi `write_llc_file` tạo tiếp thư mục con.
        if job.subfolder.is_some() {
            if let Some(chosen) = job.output.parent().and_then(Path::parent) {
                // Đã có sẵn thì lỗi này bỏ qua được; lỗi thật sẽ lộ ra khi ghi file.
                let _ = std::fs::create_dir(chosen);
            }
        }
        match engine::llc::write_llc_file(&job.output, &job.clip_name, &job.segments) {
            Ok(false) => ExportOutcome::Created,
            Ok(true) => ExportOutcome::Overwrote,
            Err(reason) => ExportOutcome::Failed(reason),
        }
    }

    fn list_media(&self, folder: &Path) -> Vec<MediaFile> {
        engine::scan::list_media(folder)
    }

    fn move_to_holding(&self, job: &MoveJob) -> MoveOutcome {
        match engine::mover::move_clip(&job.items) {
            Ok(()) => MoveOutcome::Moved,
            Err(reason) => MoveOutcome::Failed(reason),
        }
    }
}
