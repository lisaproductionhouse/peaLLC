//! GÓC NHÌN "KẾT QUẢ" của trang Dọn dẹp clip: kết quả di chuyển vào thư mục `_ChuaSuDung`.
//!
//! Hiện số clip và file đã chuyển, dung lượng đã giải phóng khỏi thư mục gốc, các lỗi (nếu có),
//! và danh sách thư mục `_ChuaSuDung` đã nhận file kèm nút mở nhanh để người dùng tự kiểm tra
//! lại lần cuối. Ứng dụng không xóa file nên mọi thứ vẫn còn nguyên trong các thư mục đó.

use gpui_kit::component::button::Button;
use gpui_kit::component::{h_flex, v_flex, Sizable as _};
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::plan::format_size;
use crate::state::{AppState, HoldingDir, LogLine, MoveRun};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{send, widgets};

const MAX_LOG_ROWS: usize = 200;
const LOG_MAX_HEIGHT: f32 = 200.0;

/// Số liệu của một lần di chuyển (đang chạy hoặc đã xong).
struct Totals<'a> {
    moved: usize,
    moved_files: usize,
    failed: usize,
    moved_mb: f64,
    holding: &'a [HoldingDir],
    log: &'a [LogLine],
}

pub fn render(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    match &state.move_run {
        MoveRun::Idle => idle_card(p).into_any_element(),
        MoveRun::Running(progress) => {
            let badge = widgets::badge(
                format!("Đang chạy {}/{}", progress.done, progress.total),
                p.info,
                p.info_wash,
            );
            let totals = Totals {
                moved: progress.moved,
                moved_files: progress.moved_files,
                failed: progress.failed,
                moved_mb: progress.moved_mb,
                holding: &progress.holding,
                log: &progress.log,
            };
            run_view(&totals, badge, p, cx).into_any_element()
        }
        MoveRun::Finished(report) => {
            let badge = if report.cancelled {
                widgets::badge("Đã hủy", p.warning, p.warning_wash)
            } else {
                widgets::badge("Hoàn tất", p.accent, p.accent_wash)
            };
            let totals = Totals {
                moved: report.moved,
                moved_files: report.moved_files,
                failed: report.failed,
                moved_mb: report.moved_mb,
                holding: &report.holding,
                log: &report.log,
            };
            run_view(&totals, badge, p, cx).into_any_element()
        }
    }
}

fn idle_card(p: &Palette) -> impl IntoElement {
    widgets::card(p).child(
        v_flex()
            .w_full()
            .items_center()
            .gap(px(4.))
            .px(px(24.))
            .py(px(36.))
            .child(icon(Glyph::Archive).size(px(22.)).text_color(p.text_muted))
            .child(
                div()
                    .mt(px(4.))
                    .font_weight(FontWeight::MEDIUM)
                    .child("Chưa di chuyển file nào"),
            )
            .child(
                div()
                    .max_w(px(420.))
                    .text_center()
                    .text_size(px(12.))
                    .text_color(p.text_muted)
                    .child("Chọn các clip ở tab Clip thừa rồi bấm “Di chuyển file”. File được chuyển vào thư mục _ChuaSuDung, không bị xóa."),
            ),
    )
}

fn run_view(
    totals: &Totals<'_>,
    state_badge: Div,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let sidecar_files = totals.moved_files.saturating_sub(totals.moved);

    let counts = h_flex()
        .w_full()
        .flex_wrap()
        .gap(px(20.))
        .px(px(14.))
        .py(px(12.))
        .child(widgets::count_chip(p.accent, totals.moved, "clip đã chuyển", p))
        .child(widgets::count_chip(
            p.text_faint,
            sidecar_files,
            "file đi kèm",
            p,
        ))
        .child(widgets::count_chip(
            if totals.failed > 0 { p.danger } else { p.text_faint },
            totals.failed,
            "lỗi",
            p,
        ))
        .child(
            div()
                .text_color(p.text_muted)
                .child(format!("giải phóng {}", format_size(totals.moved_mb))),
        );

    let holding_rows: Vec<AnyElement> = totals
        .holding
        .iter()
        .enumerate()
        .map(|(index, dir)| holding_row(index, dir, p, cx).into_any_element())
        .collect();

    let mut summary = widgets::panel(p, Glyph::Archive, "Kết quả di chuyển", state_badge)
        .child(counts);
    if !holding_rows.is_empty() {
        summary = summary.child(
            v_flex()
                .w_full()
                .border_t_1()
                .border_color(p.border)
                .children(holding_rows),
        );
    }

    let log_rows: Vec<AnyElement> = totals
        .log
        .iter()
        .rev()
        .take(MAX_LOG_ROWS)
        .map(|line| log_row(line, p).into_any_element())
        .collect();

    let mut view = v_flex().w_full().gap(px(8.)).child(summary);
    if !log_rows.is_empty() {
        view = view.child(
            widgets::panel(
                p,
                Glyph::FileCode,
                "Nhật ký lỗi",
                widgets::badge(totals.log.len().to_string(), p.text_muted, p.raised),
            )
            .child(
                v_flex()
                    .id("move-log")
                    .w_full()
                    .max_h(px(LOG_MAX_HEIGHT))
                    .overflow_y_scroll()
                    .children(log_rows),
            ),
        );
    }
    view
}

/// Một thư mục `_ChuaSuDung` đã nhận file, kèm nút mở nhanh.
fn holding_row(
    index: usize,
    dir: &HoldingDir,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .gap(px(10.))
        .px(px(14.))
        .py(px(8.))
        .child(icon(Glyph::FolderOpen).size(px(15.)).text_color(p.accent))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(12.5))
                .child(dir.path.display().to_string()),
        )
        .child(
            div()
                .flex_none()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child(format!("{} clip", dir.moved)),
        )
        .child(
            Button::new(("open-holding", index))
                .outline()
                .small()
                .icon(icon(Glyph::FolderOpen))
                .label("Mở")
                .on_click(send::<ClickEvent>(
                    cx,
                    UiEvent::OpenHoldingDir(dir.path.clone()),
                )),
        )
}

fn log_row(line: &LogLine, p: &Palette) -> impl IntoElement {
    let (color, _) = p.tone(line.tone);

    h_flex()
        .w_full()
        .gap(px(8.))
        .px(px(14.))
        .py(px(5.))
        .child(widgets::dot(color))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(12.))
                .child(line.text.clone()),
        )
}
