//! TRANG "DỌN DẸP CLIP" (Tính năng 2).
//!
//! Ba góc nhìn, chuyển bằng thanh tab ở đầu trang (giống trang Chuyển đổi LLC):
//! - Thư mục (`folders`): chọn thư mục footage cần rà soát, quét và xem tóm tắt kết quả.
//! - Clip thừa: danh sách xem trước để chọn lọc và di chuyển.
//! - Kết quả: kết quả di chuyển vào thư mục `_ChuaSuDung`.
//!
//! Thanh hành động ở đáy cột luôn hiện: nút "Quét và so sánh" nổi bật khi sẵn sàng, mờ đi kèm
//! lý do khi chưa thể quét, và đổi thành "Hủy" khi đang quét.
//!
//! STAGE (Chặng 5): `review_placeholder` và `result_placeholder` là khung tạm, sẽ được thay
//! bằng danh sách clip thừa (ảo hóa, có chọn lọc, file đi kèm) và kết quả di chuyển.

mod folders;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex, Disableable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::cleanup;
use crate::events::UiEvent;
use crate::plan::format_size;
use crate::state::{AppState, CleanupView, Page, ScanRun};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{send, widgets, workspace};

const ACTION_BAR_HEIGHT: f32 = 52.0;

pub fn render(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let body: AnyElement = match state.cleanup_view {
        CleanupView::Folders => folders::render(state, p, cx).into_any_element(),
        CleanupView::Review => review_placeholder(state, p).into_any_element(),
        CleanupView::Result => result_placeholder(p).into_any_element(),
    };

    v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .bg(p.bg)
        .child(
            v_flex()
                .id("workspace")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(
                    v_flex()
                        .w_full()
                        .max_w(px(780.))
                        .px(px(24.))
                        .py(px(12.))
                        .gap(px(10.))
                        .child(workspace::page_header(Page::Cleanup, p))
                        .child(tabs_row(state, p, cx))
                        .child(body),
                ),
        )
        .child(action_bar(state, p, cx))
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
    let blocker = cleanup::blocker(state);

    let left: AnyElement = match &state.scan {
        ScanRun::Running(progress) => {
            let fraction = if progress.total == 0 {
                0.0
            } else {
                progress.done as f32 / progress.total as f32
            };
            widgets::progress_line(
                fraction,
                format!("Đang quét {}/{} file…", progress.done, progress.total),
                p,
            )
            .into_any_element()
        }
        other => status_text(other, blocker, state.folders.len(), p).into_any_element(),
    };

    let right: AnyElement = if state.scan.is_running() {
        Button::new("cancel-scan")
            .outline()
            .label("Hủy")
            .on_click(send::<ClickEvent>(cx, UiEvent::CancelScan))
            .into_any_element()
    } else {
        let label = if matches!(state.scan, ScanRun::Finished(_)) {
            "Quét lại"
        } else {
            "Quét và so sánh"
        };
        Button::new("start-scan")
            .primary()
            .icon(icon(Glyph::Search))
            .label(label)
            .disabled(blocker.is_some())
            .when_some(blocker, |this, reason| this.tooltip(reason))
            .on_click(send::<ClickEvent>(cx, UiEvent::StartScan))
            .into_any_element()
    };

    h_flex()
        .flex_none()
        .w_full()
        .h(px(ACTION_BAR_HEIGHT))
        .px(px(24.))
        .gap(px(16.))
        .bg(p.panel)
        .border_t_1()
        .border_color(p.border)
        .child(left)
        .child(right)
}

/// Dòng tóm tắt ở bên trái thanh hành động: lý do chưa thể quét, hoặc tình trạng gần nhất.
fn status_text(
    scan: &ScanRun,
    blocker: Option<&'static str>,
    folder_count: usize,
    p: &Palette,
) -> impl IntoElement {
    let (text, color) = match (blocker, scan) {
        (Some(reason), _) => (reason.to_string(), p.text_muted),
        (None, ScanRun::Finished(report)) if report.cancelled => {
            ("Lần quét gần nhất đã bị hủy".to_string(), p.text_muted)
        }
        (None, ScanRun::Finished(report)) => (
            format!(
                "Lần quét gần nhất: {} clip chưa dùng ({})",
                report.unused.len(),
                format_size(report.unused_mb)
            ),
            p.text,
        ),
        (None, _) => (format!("Sẵn sàng quét {folder_count} thư mục"), p.text),
    };

    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_size(px(12.5))
        .text_color(color)
        .child(text)
}

// ---------------------------------------------------------------------------
// STAGE (Chặng 5): khung tạm cho hai góc nhìn chưa làm
// ---------------------------------------------------------------------------

fn review_placeholder(state: &AppState, p: &Palette) -> impl IntoElement {
    let text = match &state.scan {
        ScanRun::Finished(report) if report.unused.is_empty() => {
            "Không có clip nào chưa dùng, không cần dọn.".to_string()
        }
        ScanRun::Finished(report) => format!(
            "Đã tìm thấy {} clip chưa dùng ({}). Danh sách để chọn lọc, xem file đi kèm và di chuyển sẽ có ở Chặng 5.",
            report.unused.len(),
            format_size(report.unused_mb)
        ),
        _ => "Hãy quét thư mục ở tab Thư mục trước. Danh sách clip thừa để chọn lọc và di chuyển sẽ có ở Chặng 5."
            .to_string(),
    };

    placeholder_card(p, Glyph::Archive, "Clip thừa", text)
}

fn result_placeholder(p: &Palette) -> impl IntoElement {
    placeholder_card(
        p,
        Glyph::FolderOpen,
        "Kết quả di chuyển",
        "Chưa có lần di chuyển nào. Việc chuyển file vào thư mục _ChuaSuDung sẽ có ở Chặng 5."
            .to_string(),
    )
}

fn placeholder_card(
    p: &Palette,
    glyph: Glyph,
    title: &'static str,
    text: String,
) -> impl IntoElement {
    widgets::panel(
        p,
        glyph,
        title,
        widgets::badge("Chặng 5", p.info, p.info_wash),
    )
    .child(
        div()
            .px(px(14.))
            .py(px(18.))
            .text_size(px(12.5))
            .text_color(p.text_muted)
            .child(text),
    )
}
