//! THANH CHUYỂN TRANG ở đáy cửa sổ, đặt theo kiểu thanh "page" của DaVinci Resolve.
//!
//! Ba vùng: trái là dòng trạng thái, giữa là các trang, phải là nhãn "Giả lập" và phiên bản.
//! Trang "Chuyển đổi LLC" có thêm huy hiệu phễu + số khi đang bật bộ lọc loại trừ, để người
//! dùng luôn thấy bộ lọc đang ảnh hưởng đến số file xuất ra, kể cả khi đang ở trang khác.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::state::{AppState, Page, APP_VERSION};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{page_glyph, send, widgets};

pub const BAR_HEIGHT: f32 = 52.0;

pub fn render(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let filter_count = state.convert.active_filters();

    let buttons: Vec<AnyElement> = Page::ALL
        .iter()
        .map(|&page| {
            let badge_count = if page == Page::Convert { filter_count } else { 0 };
            page_button(page, state.page == page, badge_count, p, cx).into_any_element()
        })
        .collect();
    let (tone_color, _) = p.tone(state.status.tone);

    h_flex()
        .w_full()
        .h(px(BAR_HEIGHT))
        .flex_none()
        .px(px(14.))
        .bg(p.chrome)
        .border_t_1()
        .border_color(p.border)
        // Trái: dòng trạng thái.
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .gap(px(8.))
                .child(widgets::dot(tone_color))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(12.))
                        .text_color(p.text_muted)
                        .child(SharedString::from(state.status.text.clone())),
                ),
        )
        // Giữa: các trang.
        .child(h_flex().flex_none().gap(px(6.)).children(buttons))
        // Phải: nhãn giả lập và phiên bản.
        .child(
            h_flex()
                .flex_1()
                .justify_end()
                .gap(px(10.))
                .when(state.mock_mode, |this| {
                    this.child(widgets::badge("Giả lập", p.warning, p.warning_wash))
                })
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(p.text_faint)
                        .child(format!("v{APP_VERSION}")),
                ),
        )
}

fn page_button(
    page: Page,
    active: bool,
    badge_count: usize,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let (label_color, icon_color) = if active {
        (p.text, p.accent)
    } else {
        (p.text_muted, p.text_muted)
    };
    let hover_bg = p.hover;
    let indicator = p.accent;
    let badge_bg = p.warning;
    let badge_fg = p.on_accent;

    v_flex()
        .id(page.element_id())
        .relative()
        .w(px(124.))
        .h(px(42.))
        .items_center()
        .justify_center()
        .gap(px(2.))
        .rounded(px(8.))
        .cursor_pointer()
        .when(active, |this| this.bg(p.raised))
        .hover(move |style| style.bg(hover_bg))
        .on_click(send::<ClickEvent>(cx, UiEvent::SelectPage(page)))
        .child(icon(page_glyph(page)).size(px(17.)).text_color(icon_color))
        .child(
            div()
                .text_size(px(11.))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(label_color)
                .child(page.label()),
        )
        // Vạch nhấn ở mép trên của trang đang chọn.
        .when(active, move |this| {
            this.child(
                div()
                    .absolute()
                    .top_0()
                    .left(px(48.))
                    .w(px(28.))
                    .h(px(2.))
                    .rounded_full()
                    .bg(indicator),
            )
        })
        // Huy hiệu số bộ lọc đang bật.
        .when(badge_count > 0, move |this| {
            this.child(
                h_flex()
                    .absolute()
                    .top(px(1.))
                    .right(px(6.))
                    .h(px(15.))
                    .px(px(5.))
                    .gap(px(2.))
                    .rounded_full()
                    .bg(badge_bg)
                    .text_size(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(badge_fg)
                    .child(icon(Glyph::Funnel).size(px(8.)).text_color(badge_fg))
                    .child(badge_count.to_string()),
            )
        })
}
