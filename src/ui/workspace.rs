//! KHÔNG GIAN LÀM VIỆC (cột phải): nội dung đổi theo trang đang chọn.
//!
//! - Trang "Chuyển đổi LLC": `ui/convert` (cấu hình, xem trước, kết quả).
//! - Trang "Dọn dẹp clip": `ui/cleanup` (thư mục, clip thừa, kết quả).
//!
//! Hai trang cùng dùng `page_header`, `tabs_row` và `source_chip` ở đây.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;

use crate::app::AppRoot;
use crate::state::{AppState, Page};
use crate::theme::Palette;
use crate::ui::cleanup::{self, CleanupInputs};
use crate::ui::convert::{self, ConvertInputs};
use crate::ui::icons::{icon, Glyph};
use crate::ui::{page_glyph, widgets};

pub fn render(
    state: &AppState,
    convert_inputs: &ConvertInputs,
    cleanup_inputs: &CleanupInputs,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    match state.page {
        Page::Convert => convert::render(state, convert_inputs, p, cx).into_any_element(),
        Page::Cleanup => cleanup::render(state, cleanup_inputs, p, cx).into_any_element(),
    }
}

/// Tiêu đề trang: icon, tên và một dòng mô tả.
pub fn page_header(page: Page, p: &Palette) -> impl IntoElement {
    h_flex()
        .gap(px(12.))
        .child(
            h_flex()
                .flex_none()
                .size(px(36.))
                .justify_center()
                .rounded(px(10.))
                .bg(p.accent_wash)
                .child(icon(page_glyph(page)).size(px(18.)).text_color(p.accent)),
        )
        .child(
            v_flex()
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(page.title()),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(p.text_muted)
                        .child(page.description()),
                ),
        )
}

/// Một dòng tóm tắt dữ liệu từ MỌI timeline đã nạp ("gộp dữ liệu thông minh"):
/// icon, số timeline và clip hợp lệ, và nhãn trạng thái.
pub fn source_chip(state: &AppState, p: &Palette) -> Div {
    let summary = state.summary();

    let text = if summary.total == 0 {
        "Chưa có timeline nào".to_string()
    } else {
        let mut text = format!("{} timeline hợp lệ, {} clip", summary.valid, summary.clips);
        if summary.warnings > 0 {
            text.push_str(&format!(", {} cảnh báo", summary.warnings));
        }
        text
    };

    let (badge_text, badge_fg, badge_bg) = if summary.valid == 0 {
        ("Chưa có dữ liệu", p.text_muted, p.raised)
    } else if summary.warnings > 0 {
        ("Có cảnh báo", p.warning, p.warning_wash)
    } else {
        ("Sẵn sàng", p.accent, p.accent_wash)
    };

    h_flex()
        .min_w_0()
        .gap(px(8.))
        .child(icon(Glyph::Layers).size(px(15.)).text_color(p.text_muted))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(12.5))
                .text_color(p.text_muted)
                .child(text),
        )
        .child(widgets::badge(badge_text, badge_fg, badge_bg))
}

/// Hàng đầu của trang có nhiều góc nhìn: thanh tab ở bên trái, dải tóm tắt nguồn dữ liệu ở bên phải.
pub fn tabs_row(tabs: Vec<AnyElement>, state: &AppState, p: &Palette) -> impl IntoElement {
    h_flex()
        .w_full()
        .gap(px(12.))
        .child(widgets::tab_bar(tabs, p))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .justify_end()
                .child(source_chip(state, p)),
        )
}

/// Khung cuộn cho các góc nhìn có nội dung dài hơn màn hình (lề ngang 20, rộng tối đa 780).
pub fn scroll_body(content: impl IntoElement) -> AnyElement {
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
