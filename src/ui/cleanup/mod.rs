//! TRANG "DỌN DẸP CLIP" (Tính năng 2).
//!
//! Ba góc nhìn, chuyển bằng thanh tab ở đầu trang (giống trang Chuyển đổi LLC):
//! - Thư mục (`folders`): chọn thư mục footage cần rà soát, quét và xem tóm tắt kết quả.
//! - Clip thừa (`review`): danh sách xem trước để chọn lọc; chiếm toàn bộ chiều cao còn lại.
//! - Kết quả (`result`): kết quả di chuyển vào thư mục `_ChuaSuDung`.
//!
//! Thanh hành động ở đáy cột luôn hiện và đổi theo hoàn cảnh: "Quét và so sánh" khi chưa quét,
//! "Di chuyển file" khi đã có kết quả quét, một bước xác nhận riêng trước khi di chuyển, tiến trình
//! kèm "Hủy" khi đang chạy. Ứng dụng không bao giờ xóa file: mọi thứ chỉ được chuyển vào `_ChuaSuDung`.

mod folders;
mod result;
mod review;

pub use review::CleanupInputs;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex, Disableable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::cleanup::{self, HOLDING_DIR};
use crate::events::UiEvent;
use crate::plan::format_size;
use crate::state::{AppState, CleanupView, MoveRun, Page, ScanReport, ScanRun};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{send, widgets, workspace};

const ACTION_BAR_HEIGHT: f32 = 52.0;

pub fn render(
    state: &AppState,
    inputs: &CleanupInputs,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let in_review = state.cleanup_view == CleanupView::Review;

    // Góc nhìn Clip thừa bỏ tiêu đề trang để dành chỗ cho danh sách.
    let header = v_flex()
        .flex_none()
        .w_full()
        .px(px(20.))
        .pt(px(12.))
        .gap(px(10.))
        .when(!in_review, |this| {
            this.max_w(px(780.))
                .child(workspace::page_header(Page::Cleanup, p))
        })
        .child(tabs_row(state, p, cx));

    let body: AnyElement = match state.cleanup_view {
        CleanupView::Folders => scroll_body(folders::render(state, p, cx)),
        CleanupView::Review => review::render(state, inputs, p, cx),
        CleanupView::Result => scroll_body(result::render(state, p, cx)),
    };

    v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .bg(p.bg)
        .child(header)
        .child(body)
        .child(action_bar(state, p, cx))
}

/// Khung cuộn cho các góc nhìn có nội dung dài hơn màn hình.
fn scroll_body(content: impl IntoElement) -> AnyElement {
    v_flex()
        .id("workspace")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            v_flex()
                .w_full()
                .max_w(px(780.))
                .px(px(20.))
                .pt(px(10.))
                .pb(px(12.))
                .child(content),
        )
        .into_any_element()
}

/// Hàng tab chuyển góc nhìn; tab "Clip thừa" kèm số clip tìm thấy sau khi quét xong.
fn tabs_row(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let unused = match &state.scan {
        ScanRun::Finished(report) => Some(report.unused.len()),
        _ => None,
    };

    let tabs: Vec<AnyElement> = CleanupView::ALL
        .iter()
        .map(|&view| {
            let count = if view == CleanupView::Review {
                unused
            } else {
                None
            };
            widgets::tab(
                view.element_id(),
                view.label(),
                count,
                state.cleanup_view == view,
                p,
                send::<ClickEvent>(cx, UiEvent::SetCleanupView(view)),
            )
            .into_any_element()
        })
        .collect();

    workspace::tabs_row(tabs, state, p)
}

// ---------------------------------------------------------------------------
// Thanh hành động
// ---------------------------------------------------------------------------

fn action_bar(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let scan_blocker = cleanup::blocker(state);
    let move_blocker = cleanup::move_blocker(state);
    let confirming = state.review.confirming && !state.move_run.is_running();

    // Bên trái: tiến trình, câu xác nhận, hoặc dòng tóm tắt.
    let left: AnyElement = if let MoveRun::Running(progress) = &state.move_run {
        let fraction = fraction(progress.done, progress.total);
        widgets::progress_line(
            fraction,
            format!("Đang chuyển {}/{} clip…", progress.done, progress.total),
            p,
        )
        .into_any_element()
    } else if let ScanRun::Running(progress) = &state.scan {
        let fraction = fraction(progress.done, progress.total);
        widgets::progress_line(
            fraction,
            format!("Đang quét {}/{} file…", progress.done, progress.total),
            p,
        )
        .into_any_element()
    } else if confirming {
        confirm_text(state, p).into_any_element()
    } else {
        status_text(state, scan_blocker, move_blocker, p).into_any_element()
    };

    // Bên phải: nút chính theo hoàn cảnh.
    let right: AnyElement = if state.move_run.is_running() {
        Button::new("cancel-move")
            .outline()
            .label("Hủy")
            .on_click(send::<ClickEvent>(cx, UiEvent::CancelMove))
            .into_any_element()
    } else if state.scan.is_running() {
        Button::new("cancel-scan")
            .outline()
            .label("Hủy")
            .on_click(send::<ClickEvent>(cx, UiEvent::CancelScan))
            .into_any_element()
    } else if confirming {
        h_flex()
            .gap(px(8.))
            .child(
                Button::new("back-from-confirm")
                    .outline()
                    .label("Quay lại")
                    .on_click(send::<ClickEvent>(cx, UiEvent::CancelConfirmMove)),
            )
            .child(
                Button::new("confirm-move")
                    .primary()
                    .icon(icon(Glyph::Archive))
                    .label("Xác nhận di chuyển")
                    .on_click(send::<ClickEvent>(cx, UiEvent::ConfirmMove)),
            )
            .into_any_element()
    } else {
        match &state.scan {
            ScanRun::Finished(report) if !report.cancelled => h_flex()
                .gap(px(8.))
                .when_some(single_holding(state), |this, dir| {
                    this.child(
                        Button::new("open-holding-bar")
                            .outline()
                            .icon(icon(Glyph::FolderOpen))
                            .label("Mở thư mục _ChuaSuDung")
                            .on_click(send::<ClickEvent>(cx, UiEvent::OpenHoldingDir(dir))),
                    )
                })
                .child(
                    Button::new("rescan")
                        .outline()
                        .icon(icon(Glyph::Search))
                        .label("Quét lại")
                        .on_click(send::<ClickEvent>(cx, UiEvent::StartScan)),
                )
                .child(
                    Button::new("request-move")
                        .primary()
                        .icon(icon(Glyph::Archive))
                        .label("Di chuyển file")
                        .disabled(move_blocker.is_some())
                        .when_some(move_blocker, |this, reason| this.tooltip(reason))
                        .on_click(send::<ClickEvent>(cx, UiEvent::RequestMove)),
                )
                .into_any_element(),
            _ => Button::new("start-scan")
                .primary()
                .icon(icon(Glyph::Search))
                .label("Quét và so sánh")
                .disabled(scan_blocker.is_some())
                .when_some(scan_blocker, |this, reason| this.tooltip(reason))
                .on_click(send::<ClickEvent>(cx, UiEvent::StartScan))
                .into_any_element(),
        }
    };

    h_flex()
        .flex_none()
        .w_full()
        .h(px(ACTION_BAR_HEIGHT))
        .px(px(20.))
        .gap(px(16.))
        // Bước xác nhận được tô màu cảnh báo để không thể bấm nhầm.
        .bg(if confirming { p.warning_wash } else { p.panel })
        .border_t_1()
        .border_color(if confirming { p.warning } else { p.border })
        .child(left)
        .child(right)
}

fn fraction(done: usize, total: usize) -> f32 {
    if total == 0 {
        0.0
    } else {
        done as f32 / total as f32
    }
}

/// Thư mục `_ChuaSuDung` duy nhất của lần di chuyển gần nhất (nếu chỉ có một); nhiều thư mục thì
/// người dùng mở từng cái ở góc nhìn Kết quả.
fn single_holding(state: &AppState) -> Option<std::path::PathBuf> {
    match &state.move_run {
        MoveRun::Finished(report) if report.holding.len() == 1 => {
            Some(report.holding[0].path.clone())
        }
        _ => None,
    }
}

fn finished_report(state: &AppState) -> Option<&ScanReport> {
    match &state.scan {
        ScanRun::Finished(report) => Some(report),
        _ => None,
    }
}

/// Câu hỏi xác nhận ở bước cuối trước khi di chuyển.
fn confirm_text(state: &AppState, p: &Palette) -> impl IntoElement {
    let selected = state.review.selected_count();
    let size = finished_report(state)
        .map(|report| format_size(state.review.selected_mb(report)))
        .unwrap_or_default();

    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.warning)
        .child(format!(
            "Chuyển {selected} clip ({size}) vào {HOLDING_DIR}? File không bị xóa."
        ))
}

/// Dòng tóm tắt khi không có gì đang chạy: lý do chưa thể làm tiếp, hoặc tình trạng hiện tại.
fn status_text(
    state: &AppState,
    scan_blocker: Option<&'static str>,
    move_blocker: Option<&'static str>,
    p: &Palette,
) -> impl IntoElement {
    let (text, color) = match finished_report(state) {
        Some(report) if report.cancelled => {
            ("Lần quét gần nhất đã bị hủy".to_string(), p.text_muted)
        }
        Some(report) if report.unused.is_empty() => {
            ("Không có clip nào chưa dùng".to_string(), p.text_muted)
        }
        Some(report) => match move_blocker {
            Some(reason) => (reason.to_string(), p.text_muted),
            None => (
                format!(
                    "Đã chọn {}/{} clip, giải phóng được {}",
                    state.review.selected_count(),
                    report.unused.len(),
                    format_size(state.review.selected_mb(report))
                ),
                p.text,
            ),
        },
        None => match scan_blocker {
            Some(reason) => (reason.to_string(), p.text_muted),
            None => (
                format!("Sẵn sàng quét {} thư mục", state.folders.len()),
                p.text,
            ),
        },
    };

    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_size(px(12.5))
        .text_color(color)
        .child(text)
}
