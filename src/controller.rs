//! BỘ ĐIỀU KHIỂN: nhận `UiEvent`, cập nhật `AppState`, gọi `Backend` khi cần.
//!
//! Rust thuần (không dính GPUI) nên sau này có thể viết test trực tiếp cho module này.

use std::path::PathBuf;
use std::sync::Arc;

use crate::backend::{Backend, TimelineInspection};
use crate::events::UiEvent;
use crate::state::{AppState, StatusMessage, TimelineEntry, TimelineId, TimelineStatus, Tone};

pub struct Controller {
    backend: Arc<dyn Backend>,
}

impl Controller {
    pub fn new(backend: Arc<dyn Backend>) -> Self {
        Self { backend }
    }

    pub fn is_mock(&self) -> bool {
        self.backend.is_mock()
    }

    pub fn handle(&self, state: &mut AppState, event: UiEvent) {
        match event {
            UiEvent::SelectPage(page) => state.page = page,
            // `PickTimelines` cần hộp thoại của hệ điều hành nên do `AppRoot` đổi
            // thành `DropPaths` trước khi tới đây (xem OS-HOOK trong app.rs).
            UiEvent::PickTimelines => {}
            UiEvent::DropPaths(paths) => self.add_timelines(state, paths),
            UiEvent::RemoveTimeline(id) => remove_timeline(state, id),
            UiEvent::ClearTimelines => clear_timelines(state),
        }
    }

    fn add_timelines(&self, state: &mut AppState, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }

        let mut added = 0usize;
        let mut skipped = 0usize;
        let mut warnings = 0usize;

        for path in paths {
            if state.has_path(&path) {
                skipped += 1;
                continue;
            }

            // BACKEND: kiểm tra file thật. Với file lớn, hãy chạy nền và tạm đặt
            // `TimelineStatus::Reading`, đọc xong thì cập nhật lại mục này.
            let status = match self.backend.inspect_timeline(&path) {
                TimelineInspection::Valid { clip_count } => TimelineStatus::Valid { clip_count },
                TimelineInspection::Invalid { reason } => {
                    warnings += 1;
                    TimelineStatus::Warning { reason }
                }
            };

            let id = state.next_timeline_id();
            state.timelines.push(TimelineEntry::new(id, path, status));
            added += 1;
        }

        state.status = summarize_import(added, skipped, warnings);
    }
}

fn remove_timeline(state: &mut AppState, id: TimelineId) {
    if let Some(index) = state.timelines.iter().position(|entry| entry.id == id) {
        let removed = state.timelines.remove(index);
        state.status = StatusMessage::new(
            Tone::Info,
            format!("Đã xóa “{}” khỏi danh sách", removed.file_name),
        );
    }
}

fn clear_timelines(state: &mut AppState) {
    let count = state.timelines.len();
    if count == 0 {
        return;
    }
    state.timelines.clear();
    state.status = StatusMessage::new(Tone::Info, format!("Đã xóa {count} timeline khỏi danh sách"));
}

fn summarize_import(added: usize, skipped: usize, warnings: usize) -> StatusMessage {
    if added == 0 {
        return StatusMessage::new(
            Tone::Warning,
            format!("Đã bỏ qua {skipped} file vì đã có trong danh sách"),
        );
    }

    let mut text = format!("Đã nạp {added} file");
    if warnings > 0 {
        text.push_str(&format!(", {warnings} file có cảnh báo"));
    }
    if skipped > 0 {
        text.push_str(&format!(", bỏ qua {skipped} file trùng"));
    }

    let tone = if warnings > 0 {
        Tone::Warning
    } else {
        Tone::Success
    };
    StatusMessage::new(tone, text)
}
