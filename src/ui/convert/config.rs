//! GÓC NHÌN "CẤU HÌNH" của trang Chuyển đổi LLC.
//!
//! Ba khối: khoảng an toàn (Extension In/Out), bộ lọc loại trừ, nơi lưu file `.llc`.
//! Giải thích dài nằm trong tooltip của biểu tượng thông tin, màn hình chỉ giữ nhãn ngắn.
//!
//! Cách hoạt động của các ô nhập số:
//! - `ConvertInputs` giữ các `InputState` của GPUI Kit: đó chỉ là bộ đệm soạn thảo của
//!   giao diện (con trỏ, vùng chọn, chữ đang gõ...).
//! - Khi người dùng gõ hoặc bấm +/-, `watch` đọc chữ, đổi thành số và phát `UiEvent`.
//! - Giá trị chuẩn nằm ở `AppState.convert`. Ô nhập tự kẹp giá trị vào `min..=max` khi mất
//!   tiêu điểm (cấu hình ở `NumberSpec`), và `Controller` kẹp thêm một lần nữa.
//!
//! Mọi ô nhập số được bọc trong một khung `flex_none` có bề rộng cố định (`number_field`):
//! tự thân `NumberInput` co giãn theo chỗ trống còn lại nên nếu để trần, các ô sẽ rộng
//! hẹp khác nhau tùy phần chữ đứng cạnh.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, InputState, NumberInput};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{h_flex, v_flex, Disableable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::state::{AppState, ConvertSettings, ExtendEdge, FilterKind, NumberSpec, EXTEND_SPEC};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{emit, send, widgets};

// ---------------------------------------------------------------------------
// Ô nhập số
// ---------------------------------------------------------------------------

/// Các ô nhập số của trang; tạo một lần khi khởi động ứng dụng.
pub struct ConvertInputs {
    extend_in: Entity<InputState>,
    extend_out: Entity<InputState>,
    /// Theo thứ tự `FilterKind::index()`; `None` với bộ lọc chỉ bật/tắt.
    filters: [Option<Entity<InputState>>; 4],
}

impl ConvertInputs {
    /// Tạo các ô nhập và đăng ký lắng nghe. Hãy giữ `Vec<Subscription>` trả về: thả đi là
    /// ngừng nhận sự kiện từ ô nhập.
    pub fn new(
        initial: &ConvertSettings,
        window: &mut Window,
        cx: &mut Context<AppRoot>,
    ) -> (Self, Vec<Subscription>) {
        let mut subscriptions = Vec::new();

        let extend_in = number_input(EXTEND_SPEC, initial.extend_in, window, cx);
        subscriptions.push(watch(&extend_in, window, cx, |seconds| {
            UiEvent::SetExtend(ExtendEdge::In, seconds)
        }));

        let extend_out = number_input(EXTEND_SPEC, initial.extend_out, window, cx);
        subscriptions.push(watch(&extend_out, window, cx, |seconds| {
            UiEvent::SetExtend(ExtendEdge::Out, seconds)
        }));

        let mut filters = [None, None, None, None];
        for kind in FilterKind::ALL {
            if let Some(spec) = kind.spec() {
                let input = number_input(spec, initial.filter(kind).value, window, cx);
                subscriptions.push(watch(&input, window, cx, move |value| {
                    UiEvent::SetFilterValue(kind, value)
                }));
                filters[kind.index()] = Some(input);
            }
        }

        (
            Self {
                extend_in,
                extend_out,
                filters,
            },
            subscriptions,
        )
    }

    fn filter_input(&self, kind: FilterKind) -> Option<&Entity<InputState>> {
        self.filters[kind.index()].as_ref()
    }
}

fn number_input(
    spec: NumberSpec,
    initial: f64,
    window: &mut Window,
    cx: &mut Context<AppRoot>,
) -> Entity<InputState> {
    cx.new(|cx| {
        // Bước nhảy và giới hạn do chính ô nhập xử lý (nút +/-, phím lên/xuống, kẹp khi
        // mất tiêu điểm); đừng tự làm lại việc đó trong `Change`.
        InputState::new(window, cx)
            .default_value(spec.format(initial))
            .step(spec.step)
            .min(spec.min)
            .max(spec.max)
    })
}

/// Lắng nghe một ô nhập: mỗi lần chữ đổi và đọc được thành số thì phát `make(số)`.
/// Chữ dang dở như "", "-", "1." được bỏ qua để lần gõ kế tiếp hoàn thiện nó.
fn watch(
    input: &Entity<InputState>,
    window: &mut Window,
    cx: &mut Context<AppRoot>,
    make: impl Fn(f64) -> UiEvent + 'static,
) -> Subscription {
    cx.subscribe_in(
        input,
        window,
        move |this: &mut AppRoot, input, event: &InputEvent, _window, cx| {
            if let InputEvent::Change = event {
                let text = input.read(cx).value().to_string();
                if let Some(value) = parse_number(&text) {
                    this.dispatch(make(value), cx);
                }
            }
        },
    )
}

/// Chấp nhận cả dấu phẩy thập phân kiểu Việt Nam ("0,5").
fn parse_number(text: &str) -> Option<f64> {
    let value = text.trim().replace(',', ".").parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

/// Ô nhập số có bề rộng cố định, thẳng hàng với mọi ô khác.
fn number_field(input: &Entity<InputState>, width: f32, enabled: bool) -> Div {
    div().flex_none().w(px(width)).child(
        NumberInput::new(input)
            .small()
            .w_full()
            .disabled(!enabled),
    )
}

// ---------------------------------------------------------------------------
// Giao diện
// ---------------------------------------------------------------------------

pub fn render(
    state: &AppState,
    inputs: &ConvertInputs,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    v_flex()
        .w_full()
        .gap(px(8.))
        .child(safety_card(inputs, p))
        .child(filters_card(state, inputs, p, cx))
        .child(output_card(state, p, cx))
}

/// Khối 1: khoảng an toàn (Extension In / Out), đơn vị giây, cho phép số thập phân.
fn safety_card(inputs: &ConvertInputs, p: &Palette) -> impl IntoElement {
    let tip = widgets::info_tip(
        "safety-info",
        "Cộng thêm số giây dư trước điểm vào và sau điểm ra của mỗi đoạn cắt, để không cắt sát quá.",
    );

    widgets::panel(p, Glyph::Clock, "Khoảng an toàn", tip).child(
        h_flex()
            .w_full()
            .flex_wrap()
            .gap(px(10.))
            .px(px(14.))
            .py(px(10.))
            .child(edge_field("Trước điểm vào", &inputs.extend_in, p))
            .child(edge_field("Sau điểm ra", &inputs.extend_out, p)),
    )
}

fn edge_field(label: &'static str, input: &Entity<InputState>, p: &Palette) -> impl IntoElement {
    h_flex()
        .gap(px(8.))
        .child(div().w(px(96.)).text_color(p.text_muted).child(label))
        .child(number_field(input, 108., true))
        .child(div().text_color(p.text_muted).child("giây"))
}

/// Khối 2: bốn bộ lọc loại trừ clip không cần cắt (mặc định tắt cả bốn), xếp thành lưới
/// ngang 2x2 gồm những ô cùng kích thước. Số bộ lọc đang bật luôn hiện ở đây, trên thanh
/// trang và trên thanh trạng thái.
fn filters_card(
    state: &AppState,
    inputs: &ConvertInputs,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let active = state.convert.active_filters();

    let status_badge = if active > 0 {
        widgets::badge(
            format!("{active} bộ lọc đang bật"),
            p.warning,
            p.warning_wash,
        )
    } else {
        widgets::badge("Chưa bật bộ lọc nào", p.text_muted, p.raised)
    };

    let right = h_flex().gap(px(6.)).child(status_badge).child(
        Button::new("disable-all-filters")
            .ghost()
            .xsmall()
            .label("Tắt hết")
            .disabled(active == 0)
            .on_click(send::<ClickEvent>(cx, UiEvent::DisableAllFilters)),
    );

    let tiles: Vec<AnyElement> = FilterKind::ALL
        .iter()
        .enumerate()
        .map(|(index, &kind)| filter_tile(index, kind, state, inputs, p, cx).into_any_element())
        .collect();

    widgets::panel(p, Glyph::Funnel, "Bộ lọc loại trừ", right).child(
        h_flex()
            .w_full()
            .flex_wrap()
            .gap(px(8.))
            .px(px(10.))
            .py(px(10.))
            .children(tiles),
    )
}

/// Một bộ lọc là một ô nằm ngang: công tắc, tên kèm phép so sánh, ô nhập số và đơn vị,
/// rồi biểu tượng thông tin. Mọi cột đều có bề rộng cố định nên thẳng hàng giữa các ô.
fn filter_tile(
    index: usize,
    kind: FilterKind,
    state: &AppState,
    inputs: &ConvertInputs,
    p: &Palette,
    cx: &mut Context<AppRoot>,
) -> impl IntoElement {
    let enabled = state.convert.filter(kind).enabled;
    let border = if enabled { p.accent_soft } else { p.border };
    let name_color = if enabled { p.text } else { p.text_muted };

    let control: AnyElement = match inputs.filter_input(kind) {
        Some(input) => h_flex()
            .flex_none()
            .w(px(CONTROL_WIDTH))
            .gap(px(4.))
            .child(number_field(input, FIELD_WIDTH, enabled))
            .child(
                div()
                    .flex_none()
                    .text_color(p.text_muted)
                    .child(kind.trail()),
            )
            .into_any_element(),
        None => div()
            .flex_none()
            .w(px(CONTROL_WIDTH))
            .text_color(p.text_muted)
            .child(kind.static_note())
            .into_any_element(),
    };

    h_flex()
        .flex_1()
        .min_w(px(TILE_MIN_WIDTH))
        .h(px(40.))
        .px(px(6.))
        .gap(px(4.))
        .rounded(px(8.))
        .border_1()
        .border_color(border)
        .child(
            Switch::new(("filter-switch", index))
                .checked(enabled)
                .small()
                .on_click(emit(cx, move |on: &bool| {
                    UiEvent::SetFilterEnabled(kind, *on)
                })),
        )
        .child(
            div()
                .flex_none()
                .w(px(NAME_WIDTH))
                .text_size(px(12.))
                .text_color(name_color)
                .child(kind.short_name()),
        )
        .child(control)
        .child(widgets::info_tip(("filter-info", index), kind.tooltip()))
}

// Kích thước các cột trong ô bộ lọc (điểm ảnh logic). Tổng bề rộng một ô khoảng 284.
// `FIELD_WIDTH` đủ cho 5 chữ số (hai nút +/- chiếm khoảng 56, chữ cần khoảng 8 mỗi chữ số).
const NAME_WIDTH: f32 = 76.0;
const FIELD_WIDTH: f32 = 104.0;
const CONTROL_WIDTH: f32 = 130.0;
const TILE_MIN_WIDTH: f32 = 286.0;

/// Khối 3: nơi lưu file `.llc`.
/// - Mặc định bật: lưu cạnh file media gốc của từng clip.
/// - Thư mục xuất: nơi dự phòng khi không tìm thấy thư mục chứa file gốc, hoặc nơi lưu
///   chung cho mọi file khi người dùng tắt tùy chọn lưu cạnh file gốc.
fn output_card(state: &AppState, p: &Palette, cx: &mut Context<AppRoot>) -> impl IntoElement {
    let settings = &state.convert;
    let next_to_source = settings.save_next_to_source;
    let needs_dir = settings.needs_output_dir();
    let dir_text = settings
        .fallback_dir
        .as_ref()
        .map(|dir| dir.display().to_string());
    let has_dir = dir_text.is_some();

    let role = if next_to_source {
        "Dự phòng"
    } else {
        "Thư mục xuất"
    };
    let placeholder = if next_to_source {
        "Dùng khi không tìm thấy thư mục chứa file gốc"
    } else {
        "Chọn thư mục chung cho mọi file .llc"
    };
    let path_label = dir_text.unwrap_or_else(|| placeholder.to_string());

    let switch_row = h_flex()
        .w_full()
        .gap(px(10.))
        .px(px(14.))
        .py(px(10.))
        .child(
            Switch::new("save-next-to-source")
                .checked(next_to_source)
                .small()
                .on_click(emit(cx, |on: &bool| UiEvent::SetSaveNextToSource(*on))),
        )
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .child("Lưu cạnh file media gốc"),
        )
        .child(widgets::info_tip(
            "output-info",
            "LosslessCut tự nhận file .llc khi mở video, kể cả khi footage nằm rải rác ở nhiều ổ đĩa.",
        ));

    let dir_row = h_flex()
        .w_full()
        .gap(px(8.))
        .px(px(14.))
        .pb(px(12.))
        .child(
            div()
                .flex_none()
                .w(px(90.))
                .text_color(p.text_muted)
                .child(role),
        )
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .h(px(30.))
                .px(px(10.))
                .rounded(px(6.))
                .border_1()
                .border_color(p.border_strong)
                .bg(p.inset)
                .text_size(px(12.))
                .text_color(if has_dir { p.text } else { p.text_muted })
                .child(div().flex_1().min_w_0().truncate().child(path_label)),
        )
        .child(
            Button::new("pick-output-dir")
                .outline()
                .small()
                .icon(icon(Glyph::FolderOpen))
                .label("Chọn thư mục…")
                .on_click(send::<ClickEvent>(cx, UiEvent::PickOutputDir)),
        )
        .child(
            Button::new("clear-output-dir")
                .ghost()
                .small()
                .icon(icon(Glyph::Close))
                .tooltip("Bỏ thư mục đã chọn")
                .disabled(!has_dir)
                .on_click(send::<ClickEvent>(cx, UiEvent::SetOutputDir(None))),
        );

    let warning = h_flex()
        .w_full()
        .gap(px(6.))
        .px(px(14.))
        .pb(px(12.))
        .child(icon(Glyph::Alert).size(px(14.)).text_color(p.warning))
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.warning)
                .child("Hãy chọn thư mục xuất: khi tắt lưu cạnh file gốc, mọi file .llc sẽ vào thư mục này."),
        );

    widgets::panel(p, Glyph::FolderOpen, "Nơi lưu file .llc", div())
        .child(switch_row)
        .child(dir_row)
        .when(needs_dir, |this| this.child(warning))
}
