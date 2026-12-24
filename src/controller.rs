//! BỘ ĐIỀU KHIỂN: nhận `UiEvent`, cập nhật `AppState`, gọi `Backend` khi cần.
//!
//! Rust thuần (không dính GPUI) nên sau này có thể viết test trực tiếp cho module này.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use crate::backend::{Backend, ExportOutcome, TimelineInspection};
use crate::cleanup;
use crate::events::UiEvent;
use crate::plan::{self, format_size};
use crate::state::{
    AppState, CleanupView, ConvertRun, ConvertSettings, ConvertView, ExtendEdge, FilterKind,
    FolderId, LogLine, MoveProgress, MoveRun, Page, RunProgress, ScanFolder, ScanProgress, ScanRun,
    StatusMessage, TimelineEntry, TimelineId, TimelineStatus, Tone, UnusedClip, EXTEND_SPEC,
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
        let refresh_plan = affects_plan(&event);
        let refresh_preview = refresh_plan || matches!(event, UiEvent::SetPreviewFilter(_));

        match event {
            UiEvent::SelectPage(page) => state.page = page,

            // `PickTimelines`, `PickOutputDir` và `PickScanFolder` cần hộp thoại của hệ điều
            // hành nên do `AppRoot` đổi thành `DropPaths` / `SetOutputDir` / `AddScanFolders`
            // trước khi tới đây (xem OS-HOOK trong app.rs).
            UiEvent::PickTimelines | UiEvent::PickOutputDir | UiEvent::PickScanFolder => {}

            UiEvent::DropPaths(paths) => self.handle_drop(state, paths),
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

            UiEvent::SetCleanupView(view) => {
                state.cleanup_view = view;
                state.review.confirming = false;
            }
            UiEvent::AddScanFolders(paths) => add_scan_folders(state, paths),
            UiEvent::RemoveScanFolder(id) => remove_scan_folder(state, id),
            UiEvent::ClearScanFolders => clear_scan_folders(state),
            UiEvent::StartScan => self.start_scan(state),
            UiEvent::ScanTick => tick_scan(state),
            UiEvent::CancelScan => cancel_scan(state),

            UiEvent::SetReviewQuery(query) => {
                state.review.query = query;
                refresh_review(state);
            }
            UiEvent::SetReviewFilter(filter) => {
                state.review.filter = filter;
                refresh_review(state);
            }
            UiEvent::ToggleUnused(index, selected) => toggle_unused(state, index, selected),
            UiEvent::SelectVisible(selected) => select_visible(state, selected),
            UiEvent::RequestMove => request_move(state),
            UiEvent::CancelConfirmMove => state.review.confirming = false,
            UiEvent::ConfirmMove => confirm_move(state),
            UiEvent::MoveTick => self.tick_move(state),
            UiEvent::CancelMove => cancel_move(state),
            UiEvent::OpenHoldingDir(dir) => {
                // OS-HOOK: hiện đang MOCK, giống `OpenOutputDir`.
                state.status = StatusMessage::new(
                    Tone::Info,
                    format!("Mở thư mục {} (giả lập)", dir.display()),
                );
            }

            UiEvent::DismissToast(id) => state.toasts.retain(|toast| toast.id != id),
            UiEvent::ToastTick => {
                for toast in &mut state.toasts {
                    toast.ticks_left = toast.ticks_left.saturating_sub(1);
                }
                state.toasts.retain(|toast| toast.ticks_left > 0);
            }
        }

        // Kế hoạch xuất .llc chỉ tính lại khi timeline hoặc cấu hình đổi, không tính ở mỗi lần vẽ.
        if refresh_plan {
            state.plan = plan::build(state);
        }
        if refresh_preview {
            state.preview_visible = plan::visible_indices(&state.plan, state.preview_filter);
        }
    }

    /// Chuyển tiếp một đợt clip vào thư mục `_ChuaSuDung`. Bản giả lập gọi hàm này theo nhịp thời
    /// gian; bản thật nên chạy việc nặng ở tác vụ nền rồi báo về từng clip xong.
    fn tick_move(&self, state: &mut AppState) {
        if !state.move_run.is_running() {
            return;
        }
        let MoveRun::Running(mut progress) = std::mem::take(&mut state.move_run) else {
            return;
        };

        if cleanup::advance_move(&mut progress, self.backend.as_ref()) {
            finish_move(state, progress, false);
        } else {
            state.status = StatusMessage::new(
                Tone::Info,
                format!("Đang chuyển {}/{} clip…", progress.done, progress.total),
            );
            state.move_run = MoveRun::Running(progress);
        }
    }

    /// Xử lý file/thư mục được thả vào cửa sổ. Ở trang Dọn dẹp clip, thư mục được thêm làm thư
    /// mục rà soát còn file vẫn được nạp làm timeline; ở trang khác, mọi thứ coi là timeline.
    fn handle_drop(&self, state: &mut AppState, paths: Vec<PathBuf>) {
        if state.page != Page::Cleanup {
            self.add_timelines(state, paths);
            return;
        }

        let (dirs, files): (Vec<PathBuf>, Vec<PathBuf>) = paths
            .into_iter()
            .partition(|path| self.backend.is_directory(path));
        if !files.is_empty() {
            self.add_timelines(state, files);
        }
        if !dirs.is_empty() {
            add_scan_folders(state, dirs);
        }
    }

    /// Bắt đầu quét: liệt kê file của các thư mục rồi xếp hàng đối chiếu.
    fn start_scan(&self, state: &mut AppState) {
        if state.scan.is_running() || state.move_run.is_running() {
            return;
        }

        match cleanup::prepare(state, self.backend.as_ref()) {
            Err(reason) => state.status = StatusMessage::new(Tone::Warning, reason),
            Ok(progress) => {
                let total = progress.total;
                state.scan = ScanRun::Running(progress);
                state.cleanup_view = CleanupView::Folders;
                state.status =
                    StatusMessage::new(Tone::Info, format!("Đang quét 0/{total} file…"));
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

        if added > 0 {
            invalidate_scan(state);
        }
        state.status = summarize_import(added, skipped, warnings);
    }
}

/// Sự kiện nào làm đổi kết quả của `plan::build`.
fn affects_plan(event: &UiEvent) -> bool {
    matches!(
        event,
        UiEvent::DropPaths(_)
            | UiEvent::RemoveTimeline(_)
            | UiEvent::ClearTimelines
            | UiEvent::SetExtend(..)
            | UiEvent::SetFilterEnabled(..)
            | UiEvent::SetFilterValue(..)
            | UiEvent::DisableAllFilters
            | UiEvent::SetSaveNextToSource(_)
            | UiEvent::SetOutputDir(_)
    )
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

    if !cancelled {
        state.push_toast(tone, text.clone());
    }
    state.status = StatusMessage::new(tone, text);
    state.run = ConvertRun::Finished(report);
}

/// Kết quả quét đã cũ khi danh sách timeline hoặc thư mục đổi: bỏ đi để không hiển thị sai.
fn invalidate_scan(state: &mut AppState) {
    if matches!(state.scan, ScanRun::Finished(_)) {
        state.scan = ScanRun::Idle;
        state.review.clear();
    }
}

fn add_scan_folders(state: &mut AppState, paths: Vec<PathBuf>) {
    if state.scan.is_running() || state.move_run.is_running() {
        state.status = StatusMessage::new(
            Tone::Warning,
            "Đang quét: hãy đợi quét xong hoặc hủy trước khi đổi danh sách thư mục",
        );
        return;
    }

    let mut added = 0usize;
    let mut skipped = 0usize;
    for path in paths {
        if state.has_folder(&path) {
            skipped += 1;
            continue;
        }
        let id = state.next_folder_id();
        state.folders.push(ScanFolder {
            id,
            path,
            last_files: None,
        });
        added += 1;
    }

    if added == 0 {
        state.status = StatusMessage::new(Tone::Warning, "Thư mục đã có trong danh sách");
        return;
    }

    invalidate_scan(state);

    let mut text = format!("Đã thêm {added} thư mục");
    if skipped > 0 {
        text.push_str(&format!(", bỏ qua {skipped} thư mục trùng"));
    }
    let nested = !cleanup::nested_pairs(&state.folders).is_empty();
    if nested {
        text.push_str(". Có thư mục lồng nhau: file chung chỉ được quét một lần");
    }
    let tone = if nested { Tone::Warning } else { Tone::Success };
    state.status = StatusMessage::new(tone, text);
}

fn remove_scan_folder(state: &mut AppState, id: FolderId) {
    if state.scan.is_running() || state.move_run.is_running() {
        return;
    }
    if let Some(index) = state.folders.iter().position(|folder| folder.id == id) {
        let removed = state.folders.remove(index);
        invalidate_scan(state);
        state.status = StatusMessage::new(
            Tone::Info,
            format!("Đã bỏ thư mục “{}” khỏi danh sách", removed.path.display()),
        );
    }
}

fn clear_scan_folders(state: &mut AppState) {
    if state.scan.is_running() || state.move_run.is_running() || state.folders.is_empty() {
        return;
    }
    let count = state.folders.len();
    state.folders.clear();
    invalidate_scan(state);
    state.status = StatusMessage::new(Tone::Info, format!("Đã bỏ {count} thư mục khỏi danh sách"));
}

/// Đối chiếu thêm một đợt file. Bản giả lập gọi hàm này theo nhịp thời gian; bản thật nên để
/// tác vụ nền duyệt đĩa rồi báo về tiến độ.
fn tick_scan(state: &mut AppState) {
    if !state.scan.is_running() {
        return;
    }
    let ScanRun::Running(mut progress) = std::mem::take(&mut state.scan) else {
        return;
    };

    if cleanup::advance(&mut progress) {
        finish_scan(state, progress, false);
    } else {
        state.status = StatusMessage::new(
            Tone::Info,
            format!("Đang quét {}/{} file…", progress.done, progress.total),
        );
        state.scan = ScanRun::Running(progress);
    }
}

fn cancel_scan(state: &mut AppState) {
    if !state.scan.is_running() {
        return;
    }
    if let ScanRun::Running(progress) = std::mem::take(&mut state.scan) {
        finish_scan(state, progress, true);
    }
}

fn finish_scan(state: &mut AppState, progress: ScanProgress, cancelled: bool) {
    // Lần quét đầy đủ thì ghi lại số file của từng thư mục để hiện ở danh sách.
    if !cancelled {
        for (id, files) in &progress.folder_files {
            if let Some(folder) = state.folders.iter_mut().find(|folder| folder.id == *id) {
                folder.last_files = Some(*files);
            }
        }
    }

    let report = progress.into_report(cancelled);

    let (tone, text) = if cancelled {
        (
            Tone::Info,
            format!("Đã hủy quét sau {} file", report.scanned),
        )
    } else if report.unused.is_empty() {
        (
            Tone::Success,
            format!("Quét xong {} file: không có clip nào chưa dùng", report.scanned),
        )
    } else {
        let tone = if report.unused_ratio() > cleanup::UNUSED_WARN_RATIO {
            Tone::Warning
        } else {
            Tone::Success
        };
        (
            tone,
            format!(
                "Quét xong {} file: {} clip chưa dùng ({})",
                report.scanned,
                report.unused.len(),
                format_size(report.unused_mb)
            ),
        )
    };

    if !cancelled {
        state.push_toast(tone, text.clone());
    }
    state.status = StatusMessage::new(tone, text);
    state.scan = ScanRun::Finished(report);
    if let ScanRun::Finished(report) = &state.scan {
        state.review.reset(report);
    }
}

/// Tính lại danh sách clip hiển thị sau khi chữ tìm kiếm, nhóm lọc hoặc việc chọn đổi.
fn refresh_review(state: &mut AppState) {
    if let ScanRun::Finished(report) = &state.scan {
        state.review.refresh(report);
    } else {
        state.review.visible.clear();
    }
}

fn toggle_unused(state: &mut AppState, index: usize, selected: bool) {
    if state.move_run.is_running() {
        return;
    }
    if let Some(slot) = state.review.selected.get_mut(index) {
        *slot = selected;
    }
    state.review.confirming = false;
    refresh_review(state);
}

/// Chọn hoặc bỏ chọn mọi clip đang hiển thị (sau khi tìm kiếm và lọc).
fn select_visible(state: &mut AppState, selected: bool) {
    if state.move_run.is_running() {
        return;
    }
    let visible = state.review.visible.clone();
    for index in visible {
        if let Some(slot) = state.review.selected.get_mut(index) {
            *slot = selected;
        }
    }
    state.review.confirming = false;
    refresh_review(state);
}

/// Bấm "Di chuyển file": chưa làm gì cả, chỉ chuyển sang bước xác nhận cuối cùng.
fn request_move(state: &mut AppState) {
    if let Some(reason) = cleanup::move_blocker(state) {
        state.status = StatusMessage::new(Tone::Warning, reason);
        return;
    }
    state.review.confirming = true;
    // Hiện danh sách để người dùng nhìn lại những gì sắp được chuyển.
    state.cleanup_view = CleanupView::Review;
    state.status = StatusMessage::new(
        Tone::Info,
        "Hãy xác nhận: file không bị xóa, chỉ được chuyển vào thư mục _ChuaSuDung",
    );
}

fn confirm_move(state: &mut AppState) {
    if !state.review.confirming {
        return;
    }
    state.review.confirming = false;

    match cleanup::prepare_move(state) {
        Err(reason) => state.status = StatusMessage::new(Tone::Warning, reason),
        Ok(progress) => {
            let total = progress.total;
            state.move_run = MoveRun::Running(progress);
            state.cleanup_view = CleanupView::Result;
            state.status = StatusMessage::new(Tone::Info, format!("Đang chuyển 0/{total} clip…"));
        }
    }
}

fn cancel_move(state: &mut AppState) {
    if !state.move_run.is_running() {
        return;
    }
    if let MoveRun::Running(progress) = std::mem::take(&mut state.move_run) {
        finish_move(state, progress, true);
    }
}

fn finish_move(state: &mut AppState, progress: MoveProgress, cancelled: bool) {
    let moved: HashSet<usize> = progress.moved_indices.iter().copied().collect();
    let report = progress.into_report(cancelled);

    // Bỏ các clip đã chuyển khỏi danh sách clip thừa. Clip bị lỗi hoặc đã bỏ chọn vẫn ở lại,
    // giữ nguyên trạng thái chọn của chúng.
    if let ScanRun::Finished(scan) = &mut state.scan {
        let before = std::mem::take(&mut scan.unused);
        let mut kept = Vec::with_capacity(before.len());
        let mut kept_selected = Vec::with_capacity(before.len());
        for (index, clip) in before.into_iter().enumerate() {
            if moved.contains(&index) {
                continue;
            }
            kept_selected.push(state.review.is_selected(index));
            kept.push(clip);
        }
        scan.unused_mb = kept.iter().map(UnusedClip::total_mb).sum();
        scan.unused = kept;
        state.review.selected = kept_selected;
    }
    refresh_review(state);

    let (tone, text) = if cancelled {
        (
            Tone::Info,
            format!(
                "Đã hủy: chuyển được {} clip ({})",
                report.moved,
                format_size(report.moved_mb)
            ),
        )
    } else if report.failed > 0 {
        (
            Tone::Warning,
            format!(
                "Đã chuyển {} clip ({}), {} clip lỗi",
                report.moved,
                format_size(report.moved_mb),
                report.failed
            ),
        )
    } else {
        (
            Tone::Success,
            format!(
                "Đã chuyển {} clip ({}) vào {}",
                report.moved,
                format_size(report.moved_mb),
                cleanup::HOLDING_DIR
            ),
        )
    };

    if !cancelled {
        state.push_toast(tone, text.clone());
    }
    state.status = StatusMessage::new(tone, text);
    state.move_run = MoveRun::Finished(report);
}

fn remove_timeline(state: &mut AppState, id: TimelineId) {
    if let Some(index) = state.timelines.iter().position(|entry| entry.id == id) {
        let removed = state.timelines.remove(index);
        invalidate_scan(state);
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
    invalidate_scan(state);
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
