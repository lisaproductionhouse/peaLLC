//! Các mảnh giao diện nhỏ dùng lại ở nhiều nơi.
//!
//! Chỉ nhận dữ liệu đã chuẩn bị sẵn cùng `Palette`; không biết gì về `AppState` hay `UiEvent`.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex, Sizable as _};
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
