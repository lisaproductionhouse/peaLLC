//! BỘ ĐIỀU KHIỂN: nhận `UiEvent`, cập nhật `AppState`, gọi `Backend` khi cần.
//!
//! Rust thuần (không dính GPUI) nên sau này có thể viết test trực tiếp cho module này.

use std::path::PathBuf;
use std::sync::Arc;

use crate::backend::{Backend, TimelineInspection};
use crate::events::UiEvent;
use crate::state::{
    AppState, ConvertSettings, ExtendEdge, FilterKind, StatusMessage, TimelineEntry, TimelineId,
    TimelineStatus, Tone, EXTEND_SPEC,
};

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

            // `PickTimelines` và `PickOutputDir` cần hộp thoại của hệ điều hành nên do
            // `AppRoot` đổi thành `DropPaths` / `SetOutputDir` trước khi tới đây
            // (xem OS-HOOK trong app.rs).
            UiEvent::PickTimelines | UiEvent::PickOutputDir => {}

            UiEvent::DropPaths(paths) => self.add_timelines(state, paths),
            UiEvent::RemoveTimeline(id) => remove_timeline(state, id),
            UiEvent::ClearTimelines => clear_timelines(state),

            UiEvent::SetExtend(edge, seconds) => {
                let value = EXTEND_SPEC.clamp(seconds);
                match edge {
                    ExtendEdge::In => state.convert.extend_in = value,
                    ExtendEdge::Out => state.convert.extend_out = value,
                }
            }
            UiEvent::SetFilterEnabled(kind, enabled) => {
                state.convert.filter_mut(kind).enabled = enabled;
                state.status = filters_status(&state.convert);
            }
            UiEvent::SetFilterValue(kind, value) => {
                if let Some(spec) = kind.spec() {
                    state.convert.filter_mut(kind).value = spec.clamp(value);
                }
            }
            UiEvent::DisableAllFilters => {
                for kind in FilterKind::ALL {
                    state.convert.filter_mut(kind).enabled = false;
                }
                state.status = filters_status(&state.convert);
            }
            UiEvent::SetSaveNextToSource(enabled) => {
                state.convert.save_next_to_source = enabled;
                state.status = output_status(&state.convert);
            }
            UiEvent::SetOutputDir(dir) => {
                state.convert.fallback_dir = dir;
                state.status = output_status(&state.convert);
            }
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

/// Thông báo sau khi bật/tắt bộ lọc: luôn nói rõ số bộ lọc đang bật để người dùng không
/// bị nhầm khi thấy số file xuất ra ít hơn số clip.
fn filters_status(settings: &ConvertSettings) -> StatusMessage {
    let active = settings.active_filters();
    if active == 0 {
        StatusMessage::new(
            Tone::Info,
            "Chưa bật bộ lọc nào: mọi clip trên timeline đều được xuất file .llc",
        )
    } else {
        StatusMessage::new(
            Tone::Warning,
            format!("Đang bật {active} bộ lọc: số file .llc xuất ra có thể ít hơn số clip"),
        )
    }
}

/// Thông báo sau khi đổi tùy chọn nơi lưu file .llc.
fn output_status(settings: &ConvertSettings) -> StatusMessage {
    if settings.needs_output_dir() {
        return StatusMessage::new(
            Tone::Warning,
            "Hãy chọn thư mục xuất: đang tắt lưu cạnh file media gốc",
        );
    }

    let text = match (&settings.fallback_dir, settings.save_next_to_source) {
        (Some(dir), true) => format!(
            "Lưu file .llc cạnh file media gốc, dự phòng vào {}",
            dir.display()
        ),
        (Some(dir), false) => format!("Lưu mọi file .llc vào {}", dir.display()),
        (None, _) => "Lưu file .llc cạnh file media gốc".to_string(),
    };
    StatusMessage::new(Tone::Info, text)
}
