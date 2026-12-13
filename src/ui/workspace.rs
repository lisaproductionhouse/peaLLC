//! KHÔNG GIAN LÀM VIỆC (cột phải): nội dung đổi theo trang đang chọn.
//!
//! Chặng 1 chỉ có: tiêu đề trang, thẻ "Nguồn dữ liệu đã gộp" (số liệu từ các timeline đã
//! nạp) và thẻ "Sắp có" báo trước giao diện của các chặng sau.
//!
//! STAGE: khi làm Chặng 2-5, thay `upcoming_card` bằng giao diện thật của từng trang
//! (nên tách thành `ui/pages/convert.rs` và `ui/pages/cleanup.rs`).

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::state::{AppState, Page};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{page_glyph, widgets};

pub fn render(state: &AppState, p: &Palette, _cx: &mut Context<AppRoot>) -> impl IntoElement {
    v_flex()
        .id("workspace")
        .flex_1()
        .min_w_0()
        .h_full()
        .bg(p.bg)
        .overflow_y_scroll()
        .child(
            v_flex()
                .w_full()
                .max_w(px(880.))
                .px(px(36.))
                .py(px(30.))
                .gap(px(22.))
                .child(page_header(state.page, p))
                .child(merged_source_card(state, p))
                .child(upcoming_card(state.page, p)),
        )
}

fn page_header(page: Page, p: &Palette) -> impl IntoElement {
    v_flex()
        .gap(px(10.))
        .child(
            h_flex()
                .gap(px(12.))
                .child(
                    h_flex()
                        .flex_none()
                        .size(px(40.))
                        .justify_center()
                        .rounded(px(10.))
                        .bg(p.accent_wash)
                        .child(icon(page_glyph(page)).size(px(20.)).text_color(p.accent)),
                )
                .child(
                    div()
                        .text_size(px(22.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(page.title()),
                ),
        )
        .child(
            div()
                .max_w(px(580.))
                .text_size(px(13.))
                .text_color(p.text_muted)
                .child(page.description()),
        )
}

/// Thẻ tổng hợp dữ liệu từ MỌI timeline đã nạp ("gộp dữ liệu thông minh").
fn merged_source_card(state: &AppState, p: &Palette) -> impl IntoElement {
    let summary = state.summary();

    let (badge_text, badge_fg, badge_bg) = if summary.valid == 0 {
        ("Chưa có dữ liệu", p.text_muted, p.raised)
    } else if summary.warnings > 0 {
        ("Có cảnh báo", p.warning, p.warning_wash)
    } else {
        ("Sẵn sàng", p.accent, p.accent_wash)
    };

    let header = h_flex()
        .w_full()
        .gap(px(10.))
        .px(px(18.))
        .py(px(14.))
        .border_b_1()
        .border_color(p.border)
        .child(icon(Glyph::Layers).size(px(16.)).text_color(p.text_muted))
        .child(
            div()
                .flex_1()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("Nguồn dữ liệu đã gộp"),
        )
        .child(widgets::badge(badge_text, badge_fg, badge_bg));

    let body = if summary.total == 0 {
        empty_state(p).into_any_element()
    } else {
        let warnings = if summary.warnings > 0 {
            div()
                .text_color(p.warning)
                .font_weight(FontWeight::MEDIUM)
                .child(summary.warnings.to_string())
        } else {
            div().text_color(p.text_muted).child("Không có")
        };

        v_flex()
            .w_full()
            .child(widgets::property_row(
                "Timeline đã nạp",
                value_text(summary.total.to_string()),
                p,
                true,
            ))
            .child(widgets::property_row(
                "Timeline hợp lệ",
                value_text(summary.valid.to_string()),
                p,
                true,
            ))
            .child(widgets::property_row(
                "Clip hợp lệ",
                value_text(summary.clips.to_string()),
                p,
                true,
            ))
            .child(widgets::property_row("Cảnh báo", warnings, p, false))
            .child(
                div()
                    .px(px(18.))
                    .pt(px(4.))
                    .pb(px(14.))
                    .text_size(px(12.))
                    .text_color(p.text_muted)
                    .child(
                        "Clip của mọi timeline hợp lệ được tổng hợp tự động. \
                         Có thể nạp thêm timeline của cùng dự án bất cứ lúc nào.",
                    ),
            )
            .into_any_element()
    };

    widgets::card(p).child(header).child(body)
}

fn value_text(text: String) -> Div {
    div().font_weight(FontWeight::MEDIUM).child(text)
}

fn empty_state(p: &Palette) -> impl IntoElement {
    v_flex()
        .w_full()
        .items_center()
        .gap(px(6.))
        .px(px(24.))
        .py(px(32.))
        .child(icon(Glyph::Info).size(px(22.)).text_color(p.text_muted))
        .child(
            div()
                .mt(px(4.))
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .child("Chưa có timeline nào"),
        )
        .child(
            div()
                .max_w(px(380.))
                .text_center()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child("Thả file .xml, .fcpxml hoặc .drp vào cửa sổ, hoặc bấm “Chọn file…” ở cột bên trái."),
        )
}

// ---------------------------------------------------------------------------
// STAGE: khung báo trước giao diện của các chặng sau. XÓA khi làm xong chặng tương ứng.
// ---------------------------------------------------------------------------

struct Upcoming {
    title: &'static str,
    detail: &'static str,
}

static CONVERT_PLAN: [Upcoming; 4] = [
    Upcoming {
        title: "Khoảng an toàn",
        detail: "Cộng thêm số giây dư trước điểm vào và sau điểm ra của mỗi đoạn cắt.",
    },
    Upcoming {
        title: "Bộ lọc loại trừ",
        detail: "Bỏ qua clip không đáng cắt: file quá nhỏ, đã dùng gần hết, quá nhiều phân đoạn hoặc thiếu file gốc.",
    },
    Upcoming {
        title: "Nơi lưu file .llc",
        detail: "Lưu cạnh file gốc của từng clip, hoặc vào một thư mục chung do bạn chọn.",
    },
    Upcoming {
        title: "Xem trước và xuất hàng loạt",
        detail: "Kiểm tra kết quả dự kiến trên từng clip rồi xuất tất cả file .llc bằng một nút.",
    },
];

static CLEANUP_PLAN: [Upcoming; 4] = [
    Upcoming {
        title: "Thư mục cần rà soát",
        detail: "Thêm một hoặc nhiều thư mục chứa footage gốc.",
    },
    Upcoming {
        title: "Quét và đối chiếu",
        detail: "So sánh với mọi timeline đã nạp để tìm file quay thừa.",
    },
    Upcoming {
        title: "Xem trước clip thừa",
        detail: "Xem danh sách, chọn hoặc bỏ chọn từng file trước khi dọn.",
    },
    Upcoming {
        title: "Khu vực chờ xóa an toàn",
        detail: "Chuyển file vào khu vực chờ xóa, không bao giờ xóa vĩnh viễn tự động.",
    },
];

fn upcoming_card(page: Page, p: &Palette) -> impl IntoElement {
    let (stage, items): (&'static str, &'static [Upcoming]) = match page {
        Page::Convert => ("Chặng 2 và 3", &CONVERT_PLAN[..]),
        Page::Cleanup => ("Chặng 4 và 5", &CLEANUP_PLAN[..]),
    };

    let header = h_flex()
        .w_full()
        .gap(px(10.))
        .px(px(18.))
        .py(px(14.))
        .border_b_1()
        .border_color(p.border)
        .child(
            div()
                .flex_1()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("Sắp có trên trang này"),
        )
        .child(widgets::badge(stage, p.info, p.info_wash));

    let rows = items.iter().enumerate().map(|(index, item)| {
        h_flex()
            .w_full()
            .items_start()
            .gap(px(12.))
            .px(px(18.))
            .py(px(11.))
            .when(index + 1 < items.len(), |this| {
                this.border_b_1().border_color(p.border)
            })
            .child(
                div()
                    .flex_none()
                    .mt(px(4.))
                    .size(px(9.))
                    .rounded_full()
                    .border_1()
                    .border_color(p.border_strong),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(item.title),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_muted)
                            .child(item.detail),
                    ),
            )
    });

    widgets::card(p).child(header).children(rows)
}
