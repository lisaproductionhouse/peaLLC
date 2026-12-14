//! TRANG "CHUYỂN ĐỔI LLC" (Tính năng 1).
//!
//! Ba góc nhìn, chuyển bằng thanh tab ở đầu trang:
//! - Cấu hình (`config`): khoảng an toàn, bộ lọc loại trừ, nơi lưu file `.llc`.
//! - Xem trước (`preview`): từng clip sẽ được xuất hay bỏ qua, cập nhật ngay khi đổi cấu hình.
//! - Kết quả (`result`): tiến trình, số liệu và nhật ký của lần chuyển đổi.
//!
//! Thanh hành động ở đáy cột (`result::action_bar`) luôn hiện, dù đang ở góc nhìn nào:
//! nút "Chuyển đổi" nổi bật, đổi trạng thái theo sẵn sàng, đang xử lý, đã xong.
//!
//! Dữ liệu cho phần xem trước đến từ `plan::build` (hàm thuần, chạy ở mỗi lần vẽ).

mod config;
mod preview;
mod result;

pub use config::ConvertInputs;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::plan;
use crate::state::{AppState, ConvertView, Page};
use crate::theme::Palette;
use crate::ui::{send, workspace};

pub fn render(
    state: &AppState,
    inputs: &ConvertInputs,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let plans = plan::build(state);

    let body: AnyElement = match state.convert_view {
        ConvertView::Config => config::render(state, inputs, p, cx).into_any_element(),
        ConvertView::Preview => preview::render(state, &plans, p, cx).into_any_element(),
        ConvertView::Result => result::render(state, p).into_any_element(),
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
                        .child(workspace::page_header(Page::Convert, p))
                        .child(tabs_row(state, p, cx))
                        .child(body),
                ),
        )
        .child(result::action_bar(state, &plans.summary, p, cx))
}

/// Hàng tab chuyển góc nhìn, kèm dải tóm tắt nguồn dữ liệu ở bên phải.
fn tabs_row(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let tabs: Vec<AnyElement> = ConvertView::ALL
        .iter()
        .map(|&view| view_tab(view, state.convert_view == view, p, cx).into_any_element())
        .collect();

    h_flex()
        .w_full()
        .gap(px(12.))
        .child(
            h_flex()
                .flex_none()
                .gap(px(2.))
                .px(px(3.))
                .py(px(3.))
                .rounded(px(8.))
                .bg(p.inset)
                .border_1()
                .border_color(p.border)
                .children(tabs),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .justify_end()
                .child(workspace::source_chip(state, p)),
        )
}

fn view_tab(
    view: ConvertView,
    active: bool,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let hover_bg = p.hover;

    div()
        .id(view.element_id())
        .flex()
        .items_center()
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
        .on_click(send::<ClickEvent>(cx, UiEvent::SetConvertView(view)))
        .child(view.label())
}
