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

use gpui_kit::component::v_flex;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::plan;
use crate::state::{AppState, ConvertView, Page};
use crate::theme::Palette;
use crate::ui::{send, widgets, workspace};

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

    workspace::tabs_row(tabs, state, p)
}

fn view_tab(
    view: ConvertView,
    active: bool,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    widgets::tab(
        view.element_id(),
        view.label(),
        None,
        active,
        p,
        send::<ClickEvent>(cx, UiEvent::SetConvertView(view)),
    )
}
