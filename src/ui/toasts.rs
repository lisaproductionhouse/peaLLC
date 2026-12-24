//! THÔNG BÁO NỔI ở góc dưới bên phải, ngay trên thanh chuyển trang.
//!
//! Báo các sự kiện quan trọng kết thúc (xong chuyển đổi, xong quét, xong di chuyển). Tự biến mất
//! sau vài giây (xem `state::TOAST_TICKS`) hoặc đóng bằng nút X. Dòng trạng thái ở đáy cửa sổ vẫn
//! giữ thông điệp cuối cùng nên không có gì bị mất khi thông báo nổi biến mất.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex, Sizable as _};
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::state::{AppState, Toast};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{send, widgets};

/// Phải đặt làm phần tử con CUỐI của khung gốc (có `relative()`) để vẽ nổi lên trên cùng.
pub fn render(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let cards: Vec<AnyElement> = state
        .toasts
        .iter()
        .map(|toast| toast_card(toast, p, cx).into_any_element())
        .collect();

    v_flex()
        .absolute()
        .right(px(16.))
        .bottom(px(66.))
        .w(px(330.))
        .gap(px(8.))
        .children(cards)
}

fn toast_card(toast: &Toast, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let (color, _) = p.tone(toast.tone);

    h_flex()
        .id(("toast", toast.id as usize))
        .w_full()
        .items_start()
        .gap(px(10.))
        .pl(px(12.))
        .pr(px(6.))
        .py(px(8.))
        .rounded(px(10.))
        .bg(p.raised)
        .border_1()
        .border_color(color)
        .child(div().mt(px(5.)).child(widgets::dot(color)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(12.5))
                .child(toast.text.clone()),
        )
        .child(
            Button::new(("toast-close", toast.id as usize))
                .ghost()
                .xsmall()
                .icon(icon(Glyph::Close))
                .on_click(send::<ClickEvent>(cx, UiEvent::DismissToast(toast.id))),
        )
}
