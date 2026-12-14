//! BỘ ĐIỀU KHIỂN: nhận `UiEvent`, cập nhật `AppState`, gọi `Backend` khi cần.
//!
//! Rust thuần (không dính GPUI) nên sau này có thể viết test trực tiếp cho module này.

use std::path::PathBuf;
use std::sync::Arc;

use crate::backend::{Backend, ExportOutcome, TimelineInspection};
use crate::events::UiEvent;
use crate::plan;
use crate::state::{
    AppState, ConvertRun, ConvertSettings, ConvertView, ExtendEdge, FilterKind, LogLine,
    RunProgress, StatusMessage, TimelineEntry, TimelineId, TimelineStatus, Tone, EXTEND_SPEC,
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

            UiEvent::SetConvertView(view) => state.convert_view = view,
            UiEvent::SetPreviewFilter(filter) => state.preview_filter = filter,
            UiEvent::StartConvert => start_convert(state),
            UiEvent::ConvertTick => self.tick_convert(state),
            UiEvent::CancelConvert => cancel_convert(state),
            UiEvent::OpenOutputDir(dir) => {
                // OS-HOOK: hiện đang MOCK. Bản thật mở thư mục bằng trình quản lý file của hệ
                // điều hành (GPUI: `App::reveal_path`), nên làm ở `AppRoot::dispatch`.
                state.status = StatusMessage::new(
                    Tone::Info,
                    format!("Mở thư mục {} (giả lập)", dir.display()),
                );
            }
        }
    }

    /// Xử lý tiếp MỘT file trong hàng đợi. Bản giả lập gọi hàm này theo nhịp thời gian; bản
    /// thật nên chạy việc nặng ở tác vụ nền rồi báo về từng file xong.
    fn tick_convert(&self, state: &mut AppState) {
        if !state.run.is_running() {
            return;
        }
        let ConvertRun::Running(mut progress) = std::mem::take(&mut state.run) else {
            return;
        };

        let Some(job) = progress.queue.pop_front() else {
            finish_convert(state, progress, false);
            return;
        };

        let file = job
            .output
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| job.clip_name.clone());

        // BACKEND: ghi file .llc thật.
        match self.backend.export_llc(&job) {
            ExportOutcome::Created => {
                progress.created += 1;
                progress.note_output(&job.output);
                progress
                    .log
                    .push(LogLine::new(Tone::Success, format!("Đã tạo {file}")));
            }
            ExportOutcome::Overwrote => {
                progress.created += 1;
                progress.warnings += 1;
                progress.note_output(&job.output);
                progress.log.push(LogLine::new(
                    Tone::Warning,
                    format!("Đã ghi đè {file} (đã có file .llc cũ)"),
                ));
            }
            ExportOutcome::Failed(reason) => {
                progress.warnings += 1;
                progress.log.push(LogLine::new(
                    Tone::Danger,
                    format!("Không tạo được {file}: {reason}"),
                ));
            }
        }
        progress.done += 1;

        if progress.queue.is_empty() {
            finish_convert(state, progress, false);
        } else {
            state.status = StatusMessage::new(
                Tone::Info,
                format!("Đang tạo {}/{} file .llc…", progress.done, progress.total),
            );
            state.run = ConvertRun::Running(progress);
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
            let (status, clips) = match self.backend.inspect_timeline(&path) {
                TimelineInspection::Valid { clips } => (
                    TimelineStatus::Valid {
                        clip_count: clips.len() as u32,
                    },
                    clips,
                ),
                TimelineInspection::Invalid { reason } => {
                    warnings += 1;
                    (TimelineStatus::Warning { reason }, Vec::new())
                }
            };

            let id = state.next_timeline_id();
            state
                .timelines
                .push(TimelineEntry::new(id, path, status, clips));
            added += 1;
        }

        state.status = summarize_import(added, skipped, warnings);
    }
}

fn start_convert(state: &mut AppState) {
    if state.run.is_running() {
        return;
    }

    match plan::prepare(state) {
        Err(reason) => state.status = StatusMessage::new(Tone::Warning, reason),
        Ok(prepared) => {
            let total = prepared.jobs.len();
            state.run = ConvertRun::Running(RunProgress::new(
                prepared.jobs,
                prepared.skipped,
                prepared.warnings,
                prepared.log,
            ));
            state.convert_view = ConvertView::Result;
            state.status =
                StatusMessage::new(Tone::Info, format!("Đang tạo 0/{total} file .llc…"));
        }
    }
}

fn cancel_convert(state: &mut AppState) {
    if !state.run.is_running() {
        return;
    }
    if let ConvertRun::Running(progress) = std::mem::take(&mut state.run) {
        finish_convert(state, progress, true);
    }
}

fn finish_convert(state: &mut AppState, progress: RunProgress, cancelled: bool) {
    let report = progress.into_report(cancelled);

    let (tone, text) = if cancelled {
        (
            Tone::Info,
            format!("Đã hủy: tạo được {}/{} file .llc", report.created, report.total),
        )
    } else if report.warnings > 0 {
        (
            Tone::Warning,
            format!(
                "Đã tạo {} file .llc, có {} cảnh báo",
                report.created, report.warnings
            ),
        )
    } else {
        (Tone::Success, format!("Đã tạo {} file .llc", report.created))
    };

    state.status = StatusMessage::new(tone, text);
    state.run = ConvertRun::Finished(report);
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
