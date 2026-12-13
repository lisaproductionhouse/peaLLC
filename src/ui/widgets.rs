//! Các mảnh giao diện nhỏ dùng lại ở nhiều nơi.
//!
//! Chỉ nhận dữ liệu đã chuẩn bị sẵn cùng `Palette`; không biết gì về `AppState` hay `UiEvent`.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::theme::Palette;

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

/// Hàng "nhãn ... giá trị" kiểu bảng thuộc tính; `divider` vẽ đường kẻ mảnh bên dưới.
pub fn property_row(
    label: &'static str,
    value: impl IntoElement,
    p: &Palette,
    divider: bool,
) -> Div {
    h_flex()
        .w_full()
        .justify_between()
        .gap(px(12.))
        .px(px(18.))
        .py(px(10.))
        .when(divider, |this| this.border_b_1().border_color(p.border))
        .child(div().text_color(p.text_muted).child(label))
        .child(value)
}
