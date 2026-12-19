//! Các mảnh giao diện nhỏ dùng lại ở nhiều nơi.
//!
//! Chỉ nhận dữ liệu đã chuẩn bị sẵn cùng `Palette`; không biết gì về `AppState` hay `UiEvent`.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};

/// Logo: một "vỏ đậu" chứa ba hạt đậu.
pub fn pea_logo(p: &Palette) -> Div {
    let accent = p.accent;

    h_flex()
        .flex_none()
        .w(px(38.))
        .h(px(20.))
        .justify_center()
        .gap(px(3.))
        .rounded_full()
        .border_1()
        .border_color(accent)
        .children((0..3).map(move |_| div().size(px(7.)).rounded_full().bg(accent)))
}

/// Nhãn nhỏ dạng viên thuốc (định dạng file, số lượng, trạng thái).
pub fn badge(text: impl Into<SharedString>, fg: Hsla, bg: Hsla) -> Div {
    div()
        .flex_none()
        .px(px(8.))
        .py(px(1.))
        .rounded_full()
        .bg(bg)
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(text.into())
}

/// Chấm tròn báo sắc thái (thanh trạng thái).
pub fn dot(color: Hsla) -> Div {
    div().flex_none().size(px(7.)).rounded_full().bg(color)
}

/// Thẻ nội dung: nền cột, viền mảnh, bo góc.
pub fn card(p: &Palette) -> Div {
    v_flex()
        .w_full()
        .bg(p.panel)
        .border_1()
        .border_color(p.border)
        .rounded(px(10.))
        .overflow_hidden()
}

/// Thẻ có hàng tiêu đề (icon, tên, phần phụ ở bên phải); thêm phần thân bằng `.child(...)`.
pub fn panel(p: &Palette, glyph: Glyph, title: &'static str, right: impl IntoElement) -> Div {
    card(p).child(
        h_flex()
            .w_full()
            .gap(px(8.))
            .px(px(14.))
            .py(px(8.))
            .border_b_1()
            .border_color(p.border)
            .child(icon(glyph).size(px(15.)).text_color(p.text_muted))
            .child(
                div()
                    .flex_1()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(right),
    )
}

/// Biểu tượng thông tin: rê chuột vào để xem giải thích đầy đủ (tooltip).
/// Giữ màn hình gọn: giải thích dài nằm ở đây, không viết thẳng lên giao diện.
pub fn info_tip(id: impl Into<ElementId>, text: &'static str) -> Button {
    Button::new(id)
        .ghost()
        .xsmall()
        .icon(icon(Glyph::Info))
        .tooltip(text)
}

/// Một tab trong thanh chuyển góc nhìn của trang; `count` (nếu có) hiện thành số nhỏ sau nhãn.
pub fn tab(
    id: &'static str,
    label: &'static str,
    count: Option<usize>,
    active: bool,
    p: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hover_bg = p.hover;
    let count_color = p.text_muted;

    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(24.))
        .px(px(12.))
        .rounded(px(6.))
        .cursor_pointer()
        .text_size(px(12.))
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(if active { p.text } else { p.text_muted })
        .when(active, |this| this.bg(p.raised))
        .when(!active, move |this| {
            this.hover(move |style| style.bg(hover_bg))
        })
        .on_click(on_click)
        .child(label)
        .when_some(count, move |this, value| {
            this.child(
                div()
                    .text_size(px(11.))
                    .text_color(count_color)
                    .child(value.to_string()),
            )
        })
}

/// Khung chứa các `tab`: nền lõm, viền mảnh, bo góc.
pub fn tab_bar(tabs: Vec<AnyElement>, p: &Palette) -> Div {
    h_flex()
        .flex_none()
        .gap(px(2.))
        .px(px(3.))
        .py(px(3.))
        .rounded(px(8.))
        .bg(p.inset)
        .border_1()
        .border_color(p.border)
        .children(tabs)
}

const PROGRESS_WIDTH: f32 = 220.0;

/// Thanh tiến trình ngang kèm dòng chữ mô tả ở bên phải; `fraction` trong khoảng 0..=1.
pub fn progress_line(fraction: f32, text: String, p: &Palette) -> Div {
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
                        .w(px(PROGRESS_WIDTH * fraction.clamp(0.0, 1.0)))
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
                .child(text),
        )
}

/// Một số liệu: chấm màu, con số đậm và nhãn.
pub fn count_chip(color: Hsla, value: usize, label: &'static str, p: &Palette) -> Div {
    h_flex()
        .gap(px(7.))
        .child(dot(color))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(value.to_string()),
        )
        .child(div().text_color(p.text_muted).child(label))
}

/// Viên thuốc lọc nhóm kèm số lượng (ví dụ "Sẽ xuất 38"); `active` là nhóm đang chọn.
pub fn chip(
    id: &'static str,
    label: &'static str,
    count: usize,
    active: bool,
    p: &Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let hover_bg = p.hover;
    let (bg, fg, border) = if active {
        (p.raised, p.text, p.border_strong)
    } else {
        (p.panel, p.text_muted, p.border)
    };

    h_flex()
        .id(id)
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
        .on_click(on_click)
        .child(label)
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(count.to_string()),
        )
}
