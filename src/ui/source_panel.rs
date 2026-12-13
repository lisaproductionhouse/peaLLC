//! CỘT NGUỒN: khu vực nạp Timeline XML dùng chung cho cả hai tính năng.
//!
//! Gồm: logo, tiêu đề + nút "Xóa tất cả", khung thả file, và danh sách file đã nạp.
//! Việc thả file thật được bắt ở view gốc (`AppRoot::render`); khung thả file ở đây chỉ
//! đổi màu khi có file đang được kéo qua.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex, Disableable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::state::{AppState, TimelineEntry, TimelineStatus};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{send, widgets};

pub const PANEL_WIDTH: f32 = 340.0;

pub fn render(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    v_flex()
        .w(px(PANEL_WIDTH))
        .h_full()
        .flex_none()
        .bg(p.panel)
        .border_r_1()
        .border_color(p.border)
        .child(brand(p))
        .child(section_header(state, p, cx))
        .child(dropzone(p, cx))
        .child(timeline_list(state, p, cx))
}

fn brand(p: &Palette) -> impl IntoElement {
    h_flex()
        .flex_none()
        .h(px(64.))
        .px(px(16.))
        .gap(px(10.))
        .border_b_1()
        .border_color(p.border)
        .child(widgets::pea_logo(p))
        .child(
            v_flex()
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("peaLLC"),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(p.text_muted)
                        .child("Hậu kỳ cho DaVinci Resolve"),
                ),
        )
}

fn section_header(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let count = state.timelines.len();

    h_flex()
        .px(px(16.))
        .pt(px(16.))
        .pb(px(10.))
        .gap(px(8.))
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("Timeline XML"),
        )
        .when(count > 0, |this| {
            this.child(widgets::badge(count.to_string(), p.text_muted, p.raised))
        })
        .child(div().flex_1())
        .child(
            Button::new("clear-timelines")
                .ghost()
                .xsmall()
                .icon(icon(Glyph::Trash))
                .label("Xóa tất cả")
                .disabled(count == 0)
                .on_click(send::<ClickEvent>(cx, UiEvent::ClearTimelines)),
        )
}

fn dropzone(p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let over_border = p.accent;
    let over_bg = p.accent_wash;

    div().px(px(16.)).pb(px(12.)).child(
        v_flex()
            .id("timeline-dropzone")
            .relative()
            .h(px(152.))
            .px(px(18.))
            .items_center()
            .justify_center()
            .gap(px(4.))
            .rounded(px(10.))
            .border_1()
            .border_color(p.border_strong)
            .bg(p.inset)
            // Hiệu ứng khi đang kéo file qua khung.
            .drag_over::<ExternalPaths>(move |style, _, _, _| {
                style.border_color(over_border).bg(over_bg)
            })
            .child(icon(Glyph::Upload).size(px(22.)).text_color(p.text_muted))
            .child(
                div()
                    .mt(px(4.))
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .child("Thả file timeline vào cửa sổ"),
            )
            .child(
                div()
                    .text_center()
                    .text_size(px(12.))
                    .text_color(p.text_muted)
                    .child("Hỗ trợ .xml, .fcpxml và .drp, thả được nhiều file cùng lúc"),
            )
            .child(
                div().mt(px(8.)).child(
                    Button::new("pick-timelines")
                        .outline()
                        .small()
                        .icon(icon(Glyph::FolderOpen))
                        .label("Chọn file…")
                        .on_click(send::<ClickEvent>(cx, UiEvent::PickTimelines)),
                ),
            )
            .child(ruler(p.border_strong)),
    )
}

/// Dải vạch chia như thước timecode ở mép dưới khung thả file.
fn ruler(color: Hsla) -> impl IntoElement {
    div()
        .absolute()
        .left(px(14.))
        .right(px(14.))
        .bottom(px(7.))
        .h(px(8.))
        .flex()
        .items_end()
        .justify_between()
        .children((0..25).map(move |i| {
            div()
                .w(px(1.))
                .h(px(if i % 6 == 0 { 8. } else { 4. }))
                .bg(color)
        }))
}

fn timeline_list(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let empty = state.timelines.is_empty();

    let rows: Vec<AnyElement> = state
        .timelines
        .iter()
        .enumerate()
        .map(|(index, entry)| timeline_row(index, entry, p, cx).into_any_element())
        .collect();

    v_flex()
        .id("timeline-list")
        .flex_1()
        .min_h_0()
        .px(px(8.))
        .pb(px(8.))
        .gap(px(2.))
        .overflow_y_scroll()
        .when(empty, |this| {
            this.child(
                div()
                    .px(px(8.))
                    .py(px(6.))
                    .text_size(px(12.))
                    .text_color(p.text_muted)
                    .child("Danh sách trống"),
            )
        })
        .children(rows)
}

fn timeline_row(
    index: usize,
    entry: &TimelineEntry,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let (glyph, tile_fg, tile_bg, sub_text, sub_color) = match &entry.status {
        TimelineStatus::Valid { clip_count } => (
            Glyph::FileCode,
            p.accent,
            p.accent_wash,
            format!("{clip_count} clip hợp lệ"),
            p.text_muted,
        ),
        TimelineStatus::Warning { reason } => (
            Glyph::FileX,
            p.warning,
            p.warning_wash,
            reason.clone(),
            p.warning,
        ),
        TimelineStatus::Reading => (
            Glyph::FileCode,
            p.text_muted,
            p.raised,
            "Đang đọc…".to_string(),
            p.text_muted,
        ),
    };
    let hover_bg = p.hover;

    h_flex()
        .id(("timeline-row", index))
        .w_full()
        .gap(px(10.))
        .pl(px(10.))
        .pr(px(6.))
        .py(px(8.))
        .rounded(px(8.))
        .hover(move |style| style.bg(hover_bg))
        .child(
            h_flex()
                .flex_none()
                .size(px(32.))
                .justify_center()
                .rounded(px(8.))
                .bg(tile_bg)
                .child(icon(glyph).size(px(16.)).text_color(tile_fg)),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(entry.file_name.clone()),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(sub_color)
                        .child(sub_text),
                ),
        )
        .child(widgets::badge(entry.kind.clone(), p.text_muted, p.raised))
        .child(
            Button::new(("timeline-remove", index))
                .ghost()
                .xsmall()
                .icon(icon(Glyph::Close))
                .tooltip("Xóa khỏi danh sách")
                .on_click(send::<ClickEvent>(cx, UiEvent::RemoveTimeline(entry.id))),
        )
}
