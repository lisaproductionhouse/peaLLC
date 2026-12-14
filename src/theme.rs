//! Bảng màu "Graphite & Pea" và cách áp nó vào chủ đề của GPUI Kit.
//!
//! - `Palette` là nơi DUY NHẤT định nghĩa màu của peaLLC. Code giao diện đọc trực tiếp
//!   `Palette::dark()`.
//! - `install()` đẩy cùng bảng màu đó vào `Theme` của GPUI Kit, để các component có sẵn
//!   (Button, Input, Switch... ở các chặng sau) tự khớp với giao diện của app.
//!
//! Nền là xám than trung tính (giống các phần mềm dựng phim), màu nhấn là xanh "hạt đậu"
//! dịu, dùng đồng thời cho hành động chính và trạng thái "hợp lệ / sẵn sàng".

use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::{px, rgb, rgba, App, Hsla};

use crate::state::Tone;

#[derive(Clone, Copy)]
pub struct Palette {
    // Bề mặt, từ sâu đến nổi.
    /// Thanh chuyển trang ở đáy (sâu nhất).
    pub chrome: Hsla,
    /// Vùng lõm: khung thả file, ô nhập.
    pub inset: Hsla,
    /// Không gian làm việc (cột phải).
    pub bg: Hsla,
    /// Cột nguồn dữ liệu (cột trái) và các thẻ.
    pub panel: Hsla,
    /// Phần tử nổi: chip, nút phụ, trang đang chọn.
    pub raised: Hsla,
    pub hover: Hsla,

    // Đường viền.
    pub border: Hsla,
    pub border_strong: Hsla,

    // Chữ.
    pub text: Hsla,
    pub text_muted: Hsla,
    pub text_faint: Hsla,

    // Màu nhấn "hạt đậu".
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub accent_active: Hsla,
    pub on_accent: Hsla,
    pub accent_wash: Hsla,
    /// Nền xanh đậm hơn `accent_wash`: phần khoảng an toàn trên thanh đoạn cắt.
    pub accent_soft: Hsla,
    pub selection: Hsla,

    // Ngữ nghĩa.
    pub warning: Hsla,
    pub warning_wash: Hsla,
    pub danger: Hsla,
    pub danger_wash: Hsla,
    pub info: Hsla,
    pub info_wash: Hsla,
}

impl Palette {
    pub fn dark() -> Self {
        let solid = |hex: u32| -> Hsla { rgb(hex).into() };
        let alpha = |hex: u32| -> Hsla { rgba(hex).into() };

        Self {
            chrome: solid(0x17181A),
            inset: solid(0x1A1B1E),
            bg: solid(0x1D1E21),
            panel: solid(0x232529),
            raised: solid(0x2A2C31),
            hover: solid(0x2F3238),

            border: solid(0x33363C),
            border_strong: solid(0x474B53),

            text: solid(0xE9EAEC),
            text_muted: solid(0xA0A5AE),
            text_faint: solid(0x7A808A),

            accent: solid(0x8ED1A0),
            accent_hover: solid(0xA2DCB1),
            accent_active: solid(0x79C48C),
            on_accent: solid(0x0E2016),
            accent_wash: alpha(0x8ED1A01F),
            accent_soft: alpha(0x8ED1A05C),
            selection: alpha(0x8ED1A040),

            warning: solid(0xE6B65C),
            warning_wash: alpha(0xE6B65C21),
            danger: solid(0xEE7B72),
            danger_wash: alpha(0xEE7B7221),
            info: solid(0x7FB4E8),
            info_wash: alpha(0x7FB4E81F),
        }
    }

    /// Cặp (màu chữ/chấm, màu nền mờ) cho một sắc thái thông báo.
    pub fn tone(&self, tone: Tone) -> (Hsla, Hsla) {
        match tone {
            Tone::Info => (self.info, self.info_wash),
            Tone::Success => (self.accent, self.accent_wash),
            Tone::Warning => (self.warning, self.warning_wash),
            Tone::Danger => (self.danger, self.danger_wash),
        }
    }
}

/// Áp bảng màu vào chủ đề của GPUI Kit. Gọi sau `gpui_kit::init(cx)`.
pub fn install(cx: &mut App) {
    // Ép chế độ tối, không theo giao diện sáng/tối của hệ điều hành.
    Theme::change(ThemeMode::Dark, None, cx);

    let p = Palette::dark();

    // Chỉnh màu trong một lần `update` riêng, SAU khi đã đổi chế độ.
    Theme::update(cx, |theme| {
        theme.radius = px(8.);
        theme.radius_lg = px(12.);
        theme.shadow = false;

        let c = &mut theme.colors;

        // Nền, chữ, viền.
        c.background = p.bg;
        c.foreground = p.text;
        c.border = p.border;
        c.input = p.border_strong;
        c.muted = p.raised;
        c.muted_foreground = p.text_muted;
        c.accent = p.hover;
        c.accent_foreground = p.text;
        c.popover = p.raised;
        c.popover_foreground = p.text;
        c.ring = p.accent;
        c.caret = p.accent;
        c.selection = p.selection;
        c.drop_target = p.accent_wash;
        c.drag_border = p.accent;
        c.scrollbar_thumb = p.border_strong;
        c.scrollbar_thumb_hover = p.text_faint;

        // Cột bên, thanh tiêu đề, thanh trạng thái.
        c.sidebar = p.panel;
        c.sidebar_foreground = p.text;
        c.sidebar_border = p.border;
        c.sidebar_accent = p.hover;
        c.sidebar_accent_foreground = p.text;
        c.sidebar_primary = p.accent;
        c.sidebar_primary_foreground = p.on_accent;
        c.title_bar = p.chrome;
        c.title_bar_border = p.border;
        c.status_bar = p.chrome;
        c.status_bar_border = p.border;

        // Nút chính: xanh hạt đậu.
        c.primary = p.accent;
        c.primary_hover = p.accent_hover;
        c.primary_active = p.accent_active;
        c.primary_foreground = p.on_accent;
        c.button_primary = p.accent;
        c.button_primary_hover = p.accent_hover;
        c.button_primary_active = p.accent_active;
        c.button_primary_foreground = p.on_accent;

        // Nút mặc định (phụ) và nút ghost.
        c.secondary = p.raised;
        c.secondary_hover = p.hover;
        c.secondary_active = p.border;
        c.secondary_foreground = p.text;
        c.button = p.raised;
        c.button_hover = p.hover;
        c.button_active = p.border;
        c.button_foreground = p.text;
        c.button_secondary = p.raised;
        c.button_secondary_hover = p.hover;
        c.button_secondary_active = p.border;
        c.button_secondary_foreground = p.text;

        // Trạng thái.
        c.success = p.accent;
        c.success_hover = p.accent_hover;
        c.success_active = p.accent_active;
        c.success_foreground = p.on_accent;
        c.warning = p.warning;
        c.warning_hover = p.warning;
        c.warning_active = p.warning;
        c.warning_foreground = p.on_accent;
        c.danger = p.danger;
        c.danger_hover = p.danger;
        c.danger_active = p.danger;
        c.danger_foreground = p.on_accent;
        c.button_danger = p.danger;
        c.button_danger_hover = p.danger;
        c.button_danger_active = p.danger;
        c.button_danger_foreground = p.on_accent;
        c.info = p.info;
        c.info_hover = p.info;
        c.info_active = p.info;
        c.info_foreground = p.on_accent;
    });
}
