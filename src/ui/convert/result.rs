//! GÓC NHÌN "KẾT QUẢ" và THANH HÀNH ĐỘNG của trang Chuyển đổi LLC.
//!
//! - Góc nhìn Kết quả: số file đã tạo, số clip bị bỏ qua do bộ lọc, số cảnh báo (ghi đè, thiếu
//!   file gốc, không có nơi lưu...) và nhật ký từng dòng, mới nhất ở trên cùng.
//! - Thanh hành động ở đáy cột luôn hiện: dòng tóm tắt kế hoạch (hoặc tiến trình) ở bên trái,
//!   nút chính ở bên phải. Nút "Chuyển đổi" nổi bật khi sẵn sàng, mờ đi kèm lý do khi chưa thể
//!   chạy, và đổi thành "Hủy" khi đang xử lý.
//!
//! BACKEND: không có gì ở đây phải đổi khi nối backend thật; mọi thứ đọc từ `state.run`.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::component::Disableable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::plan::{self, PlanSummary};
use crate::state::{AppState, ConvertRun, LogLine, RunProgress, Tone};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{send, widgets};

const ACTION_BAR_HEIGHT: f32 = 52.0;
const PROGRESS_WIDTH: f32 = 220.0;
const LOG_MAX_HEIGHT: f32 = 230.0;
const MAX_LOG_ROWS: usize = 300;

// ---------------------------------------------------------------------------
// Góc nhìn Kết quả
// ---------------------------------------------------------------------------

pub fn render(state: &AppState, p: &Palette) -> impl IntoElement {
    match &state.run {
        ConvertRun::Idle => idle_card(p).into_any_element(),
        ConvertRun::Running(progress) => {
            let badge = widgets::badge(
                format!("Đang chạy {}/{}", progress.done, progress.total),
                p.info,
                p.info_wash,
            );
            run_view(
                progress.created,
                progress.skipped,
                progress.warnings,
                &progress.log,
                badge,
                p,
            )
            .into_any_element()
        }
        ConvertRun::Finished(report) => {
            let badge = if report.cancelled {
                widgets::badge("Đã hủy", p.warning, p.warning_wash)
            } else {
                widgets::badge("Hoàn tất", p.accent, p.accent_wash)
            };
            run_view(
                report.created,
                report.skipped,
                report.warnings,
                &report.log,
                badge,
                p,
            )
            .into_any_element()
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
            .child(icon(Glyph::Scissors).size(px(22.)).text_color(p.text_muted))
            .child(
                div()
                    .mt(px(4.))
                    .font_weight(FontWeight::MEDIUM)
                    .child("Chưa chuyển đổi"),
            )
            .child(
                div()
                    .text_center()
                    .text_size(px(12.))
                    .text_color(p.text_muted)
                    .child("Bấm “Chuyển đổi” ở thanh bên dưới để tạo file .llc theo cấu hình hiện tại."),
            ),
    )
}

/// Thẻ số liệu và thẻ nhật ký của một lần chạy (đang chạy, đã xong hoặc đã hủy).
fn run_view(
    created: usize,
    skipped: usize,
    warnings: usize,
    log: &[LogLine],
    state_badge: Div,
    p: &Palette,
) -> impl IntoElement {
    let counts = h_flex()
        .w_full()
        .flex_wrap()
        .gap(px(20.))
        .px(px(14.))
        .py(px(12.))
        .child(count(p.accent, created, "đã tạo", p))
        .child(count(p.text_faint, skipped, "bỏ qua do bộ lọc", p))
        .child(count(
            if warnings > 0 { p.warning } else { p.text_faint },
            warnings,
            "cảnh báo",
            p,
        ));

    let log_rows: Vec<AnyElement> = log
        .iter()
        .rev()
        .take(MAX_LOG_ROWS)
        .map(|line| log_row(line, p).into_any_element())
        .collect();

    let log_body: AnyElement = if log_rows.is_empty() {
        div()
            .px(px(14.))
            .py(px(14.))
            .text_size(px(12.))
            .text_color(p.text_muted)
            .child("Chưa có mục nhật ký nào.")
            .into_any_element()
    } else {
        v_flex()
            .id("convert-log")
            .w_full()
            .max_h(px(LOG_MAX_HEIGHT))
            .overflow_y_scroll()
            .children(log_rows)
            .into_any_element()
    };

    v_flex()
        .w_full()
        .gap(px(8.))
        .child(widgets::panel(p, Glyph::Scissors, "Kết quả chuyển đổi", state_badge).child(counts))
        .child(
            widgets::panel(
                p,
                Glyph::FileCode,
                "Nhật ký",
                widgets::badge(log.len().to_string(), p.text_muted, p.raised),
            )
            .child(log_body),
        )
}

/// Một số liệu: chấm màu, con số đậm và nhãn.
fn count(color: Hsla, value: usize, label: &'static str, p: &Palette) -> impl IntoElement {
    h_flex()
        .gap(px(7.))
        .child(widgets::dot(color))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(value.to_string()),
        )
        .child(div().text_color(p.text_muted).child(label))
}

fn log_row(line: &LogLine, p: &Palette) -> impl IntoElement {
    let (color, _) = p.tone(line.tone);
    let text_color = if line.tone == Tone::Success {
        p.text_muted
    } else {
        p.text
    };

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
                .text_color(text_color)
                .child(line.text.clone()),
        )
}

// ---------------------------------------------------------------------------
// Thanh hành động
// ---------------------------------------------------------------------------

pub fn action_bar(
    state: &AppState,
    summary: &PlanSummary,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let blocker = plan::blocker(state, summary);

    let left: AnyElement = match &state.run {
        ConvertRun::Running(progress) => progress_block(progress, p).into_any_element(),
        _ => plan_text(summary, blocker, state.convert.needs_output_dir(), p).into_any_element(),
    };

    let right: AnyElement = match &state.run {
        ConvertRun::Running(_) => Button::new("cancel-convert")
            .outline()
            .label("Hủy")
            .on_click(send::<ClickEvent>(cx, UiEvent::CancelConvert))
            .into_any_element(),
        ConvertRun::Finished(report) => h_flex()
            .gap(px(8.))
            .when_some(report.common_dir.clone(), |this, dir| {
                this.child(
                    Button::new("open-output-dir")
                        .outline()
                        .icon(icon(Glyph::FolderOpen))
                        .label("Mở thư mục")
                        .on_click(send::<ClickEvent>(cx, UiEvent::OpenOutputDir(dir))),
                )
            })
            .child(convert_button(blocker, cx))
            .into_any_element(),
        ConvertRun::Idle => convert_button(blocker, cx).into_any_element(),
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

/// Nút chính: nổi bật khi sẵn sàng; khi chưa thể chạy thì mờ đi và tooltip nêu lý do.
fn convert_button(blocker: Option<&'static str>, cx: &mut Context<AppRoot>) -> impl IntoElement {
    Button::new("start-convert")
        .primary()
        .icon(icon(Glyph::Scissors))
        .label("Chuyển đổi")
        .disabled(blocker.is_some())
        .when_some(blocker, |this, reason| this.tooltip(reason))
        .on_click(send::<ClickEvent>(cx, UiEvent::StartConvert))
}

fn progress_block(progress: &RunProgress, p: &Palette) -> impl IntoElement {
    let fraction = if progress.total == 0 {
        0.0
    } else {
        progress.done as f32 / progress.total as f32
    };

    h_flex()
        .flex_1()
        .min_w_0()
        .gap(px(12.))
        .child(
            div()
                .flex_none()
                .w(px(PROGRESS_WIDTH))
                .h(px(6.))
                .rounded_full()
                .bg(p.border)
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(px(PROGRESS_WIDTH * fraction))
                        .rounded_full()
                        .bg(p.accent),
                ),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child(format!(
                    "Đang tạo {}/{} file .llc…",
                    progress.done, progress.total
                )),
        )
}

/// Dòng tóm tắt kế hoạch, hoặc lý do chưa thể chạy.
fn plan_text(
    summary: &PlanSummary,
    blocker: Option<&'static str>,
    needs_dir: bool,
    p: &Palette,
) -> impl IntoElement {
    let (text, color) = match blocker {
        Some(reason) => (reason.to_string(), if needs_dir { p.warning } else { p.text_muted }),
        None => (
            format!(
                "Dự kiến tạo {} file .llc, bỏ qua {} clip",
                summary.export, summary.skipped
            ),
            p.text,
        ),
    };

    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_size(px(12.5))
        .text_color(color)
        .child(text)
}
