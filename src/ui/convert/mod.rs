//! TRANG "CHUYỂN ĐỔI LLC" (Tính năng 1).
//!
//! Ba góc nhìn, chuyển bằng thanh tab ở đầu trang:
//! - Cấu hình (`config`): khoảng an toàn, bộ lọc loại trừ, nơi lưu file `.llc`.
//! - Xem trước (`preview`): từng clip sẽ được xuất hay bỏ qua, cập nhật ngay khi đổi cấu hình.
//!   Là danh sách ảo hóa chiếm trọn chiều cao còn lại nên bỏ tiêu đề trang để dành chỗ.
//! - Kết quả (`result`): tiến trình, số liệu và nhật ký của lần chuyển đổi.
//!
//! Thanh hành động ở đáy cột (`result::action_bar`) luôn hiện, dù đang ở góc nhìn nào:
//! nút "Chuyển đổi" nổi bật, đổi trạng thái theo sẵn sàng, đang xử lý, đã xong.
//!
//! Dữ liệu cho phần xem trước là `AppState.plan`, được `Controller` tính lại mỗi khi timeline hoặc
//! cấu hình đổi (xem `plan::build`), không tính ở mỗi lần vẽ.

mod config;
mod preview;
mod result;

pub use config::ConvertInputs;

use gpui_kit::component::v_flex;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::state::{AppState, ConvertView, Page};
use crate::theme::Palette;
use crate::ui::{send, widgets, workspace};

pub fn render(
    state: &AppState,
    inputs: &ConvertInputs,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let in_preview = state.convert_view == ConvertView::Preview;

    let header = v_flex()
        .flex_none()
        .w_full()
        .px(px(20.))
        .pt(px(12.))
        .gap(px(10.))
        .when(!in_preview, |this| {
            this.max_w(px(780.))
                .child(workspace::page_header(Page::Convert, p))
        })
        .child(tabs_row(state, p, cx));

    let body: AnyElement = match state.convert_view {
        ConvertView::Config => workspace::scroll_body(config::render(state, inputs, p, cx)),
        ConvertView::Preview => preview::render(state, p, cx),
        ConvertView::Result => workspace::scroll_body(result::render(state, p)),
    };

    v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .bg(p.bg)
        .child(header)
        .child(body)
        .child(result::action_bar(state, &state.plan.summary, p, cx))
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
