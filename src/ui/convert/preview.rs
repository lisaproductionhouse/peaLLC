//! GÓC NHÌN "XEM TRƯỚC": từng clip sẽ được xuất hay bỏ qua, và vì sao.
//!
//! Danh sách vẽ lại ở mỗi lần đổi cấu hình, nên người dùng thấy ngay tác dụng của khoảng an
//! toàn (thanh đoạn cắt phình ra, các đoạn gần nhau được gộp lại) và của từng bộ lọc.
//!
//! Thanh đoạn cắt vẽ vị trí các đoạn được dùng trên thời lượng của file gốc: nét đậm là đoạn
//! thực sự dùng trên timeline, nét nhạt là phần khoảng an toàn cộng thêm.
//!
//! STAGE (Chặng 6): danh sách chưa ảo hóa nên chỉ vẽ tối đa `MAX_ROWS` dòng đầu. Khi làm danh sách
//! clip thừa ở Chặng 5, hãy dùng chung một danh sách ảo hóa cho cả hai nơi.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::plan::{format_size, Decision, PlanItem, PlanSet};
use crate::state::{AppState, PreviewFilter};
use crate::theme::Palette;
use crate::ui::{send, widgets};

/// Số dòng tối đa được vẽ.
const MAX_ROWS: usize = 300;
/// Chiều cao tối đa của danh sách; vượt quá thì cuộn trong khung.
const LIST_MAX_HEIGHT: f32 = 300.0;

const BAR_WIDTH: f32 = 132.0;
const COL_SIZE: f32 = 62.0;
const COL_USED: f32 = 44.0;
const COL_SEGMENTS: f32 = 34.0;
const COL_RESULT: f32 = 112.0;

pub fn render(
    state: &AppState,
    plans: &PlanSet<'_>,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let filter = state.preview_filter;
    let visible: Vec<&PlanItem<'_>> = plans
        .items
        .iter()
        .filter(|item| matches_filter(filter, item))
        .collect();

    let chips: Vec<AnyElement> = PreviewFilter::ALL
        .iter()
        .map(|&kind| {
            let count = match kind {
                PreviewFilter::All => plans.summary.total,
                PreviewFilter::Export => plans.summary.export,
                PreviewFilter::Skipped => plans.summary.skipped,
            };
            filter_chip(kind, count, filter == kind, p, cx).into_any_element()
        })
        .collect();

    let capped = visible.len() > MAX_ROWS;
    let rows: Vec<AnyElement> = visible
        .iter()
        .take(MAX_ROWS)
        .enumerate()
        .map(|(index, item)| clip_row(index, item, p).into_any_element())
        .collect();

    let list: AnyElement = if plans.items.is_empty() {
        empty_note("Chưa có clip nào để xem trước. Nạp timeline hợp lệ ở cột bên trái.", p)
            .into_any_element()
    } else if rows.is_empty() {
        empty_note("Không có clip nào trong nhóm này.", p).into_any_element()
    } else {
        v_flex()
            .id("preview-list")
            .w_full()
            .max_h(px(LIST_MAX_HEIGHT))
            .overflow_y_scroll()
            .children(rows)
            .into_any_element()
    };

    v_flex()
        .w_full()
        .gap(px(8.))
        .child(
            h_flex()
                .w_full()
                .gap(px(6.))
                .children(chips)
                .child(div().flex_1())
                .when(capped, |this| {
                    this.child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_muted)
                            .child(format!("Đang hiển thị {MAX_ROWS}/{} clip", visible.len())),
                    )
                }),
        )
        .child(widgets::card(p).child(header_row(p)).child(list))
}

fn matches_filter(filter: PreviewFilter, item: &PlanItem<'_>) -> bool {
    match filter {
        PreviewFilter::All => true,
        PreviewFilter::Export => item.plan.decision == Decision::Export,
        PreviewFilter::Skipped => item.plan.decision != Decision::Export,
    }
}

fn filter_chip(
    kind: PreviewFilter,
    count: usize,
    active: bool,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let hover_bg = p.hover;
    let (bg, fg, border) = if active {
        (p.raised, p.text, p.border_strong)
    } else {
        (p.panel, p.text_muted, p.border)
    };

    h_flex()
        .id(kind.element_id())
        .h(px(26.))
        .px(px(10.))
        .gap(px(6.))
        .rounded_full()
        .border_1()
        .border_color(border)
        .bg(bg)
        .cursor_pointer()
        .text_size(px(12.))
        .text_color(fg)
        .when(!active, move |this| {
            this.hover(move |style| style.bg(hover_bg))
        })
        .on_click(send::<ClickEvent>(cx, UiEvent::SetPreviewFilter(kind)))
        .child(kind.label())
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(count.to_string()),
        )
}

fn header_row(p: &Palette) -> impl IntoElement {
    let title = |text: &'static str| {
        div()
            .flex_none()
            .text_size(px(11.))
            .text_color(p.text_muted)
            .child(text)
    };

    h_flex()
        .w_full()
        .h(px(26.))
        .gap(px(8.))
        .px(px(12.))
        .border_b_1()
        .border_color(p.border)
        // Cột chấm trạng thái + tên clip.
        .child(div().flex_none().w(px(7.)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(11.))
                .text_color(p.text_muted)
                .child("Clip"),
        )
        .child(title("Đoạn cắt").w(px(BAR_WIDTH)))
        .child(title("Dung lượng").w(px(COL_SIZE)).text_right())
        .child(title("Đã dùng").w(px(COL_USED)).text_right())
        .child(title("Đoạn").w(px(COL_SEGMENTS)).text_right())
        .child(title("Kết quả").w(px(COL_RESULT)))
}

fn clip_row(index: usize, item: &PlanItem<'_>, p: &Palette) -> impl IntoElement {
    let exported = item.plan.decision == Decision::Export;
    let name_color = if exported { p.text } else { p.text_muted };
    let hover_bg = p.hover;

    let (badge_text, badge_fg, badge_bg) = match item.plan.decision {
        Decision::Export => ("Sẽ xuất", p.accent, p.accent_wash),
        Decision::Skip(reason) if reason.is_warning() => {
            (reason.label(), p.warning, p.warning_wash)
        }
        Decision::Skip(reason) => (reason.label(), p.text_muted, p.raised),
    };

    let cell = |width: f32, text: String| {
        div()
            .flex_none()
            .w(px(width))
            .text_right()
            .text_size(px(12.))
            .text_color(p.text_muted)
            .child(text)
    };

    h_flex()
        .id(("clip-row", index))
        .w_full()
        .h(px(32.))
        .gap(px(8.))
        .px(px(12.))
        .hover(move |style| style.bg(hover_bg))
        .child(widgets::dot(if exported { p.accent } else { p.text_faint }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(name_color)
                .child(item.clip.name.clone()),
        )
        .child(segment_bar(item, p))
        .child(cell(COL_SIZE, format_size(item.clip.size_mb)))
        .child(cell(COL_USED, format!("{:.0}%", item.plan.used_pct)))
        .child(cell(COL_SEGMENTS, item.plan.merged.len().to_string()))
        .child(
            div()
                .flex_none()
                .w(px(COL_RESULT))
                .child(widgets::badge(badge_text, badge_fg, badge_bg)),
        )
}

/// Thanh đoạn cắt: nét nhạt là các đoạn sau khi cộng khoảng an toàn và gộp, nét đậm là đoạn
/// thực sự dùng trên timeline.
fn segment_bar(item: &PlanItem<'_>, p: &Palette) -> impl IntoElement {
    let exported = item.plan.decision == Decision::Export;
    let (solid, soft) = if exported {
        (p.accent, p.accent_soft)
    } else {
        (p.text_faint, p.border_strong)
    };

    let total = item.clip.total_secs.max(0.001);
    let to_px = move |secs: f64| -> f32 { ((secs / total).clamp(0.0, 1.0) as f32) * BAR_WIDTH };
    let span = move |(start, end): (f64, f64), color: Hsla| -> Div {
        let left = to_px(start);
        let width = (to_px(end) - left).max(2.0);
        div()
            .absolute()
            .left(px(left))
            .top_0()
            .h_full()
            .w(px(width))
            .rounded_full()
            .bg(color)
    };

    div()
        .relative()
        .flex_none()
        .w(px(BAR_WIDTH))
        .h(px(8.))
        .rounded_full()
        .bg(p.inset)
        .overflow_hidden()
        .children(item.plan.merged.iter().map(|&range| span(range, soft)))
        .children(item.clip.segments.iter().map(|&range| span(range, solid)))
}

fn empty_note(text: &'static str, p: &Palette) -> impl IntoElement {
    div()
        .w_full()
        .px(px(14.))
        .py(px(24.))
        .text_center()
        .text_size(px(12.5))
        .text_color(p.text_muted)
        .child(text)
}
