//! GÓC NHÌN "KẾT QUẢ" và THANH HÀNH ĐỘNG của trang Chuyển đổi LLC.
//!
//! - Góc nhìn Kết quả: số file đã tạo, số clip bị bỏ qua do bộ lọc, số cảnh báo (ghi đè, thiếu
//!   file gốc, không có nơi lưu...) và nhật ký từng dòng, mới nhất ở trên cùng.
//! - Thanh hành động ở đáy cột luôn hiện: dòng tóm tắt kế hoạch (hoặc tiến trình) ở bên trái,
//!   nút chính ở bên phải. Nút "Chuyển đổi" nổi bật khi sẵn sàng, mờ đi kèm lý do khi chưa thể
//!   chạy, và đổi thành "Hủy" khi đang xử lý.
//!
//! BACKEND: không có gì ở đây phải đổi khi nối backend thật; mọi thứ đọc từ `state.run`.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::gpui_base::Disableable;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::app::AppRoot;
use crate::events::UiEvent;
use crate::plan::{self, PlanSummary};
use crate::state::{AppState, ConvertRun, LogLine, RunProgress, Tone};
use crate::theme::Palette;
use crate::ui::icons::{icon, Glyph};
use crate::ui::{send, widgets};

const ACTION_BAR_HEIGHT: f32 = 52.0;
const PROGRESS_WIDTH: f32 = 220.0;
const LOG_MAX_HEIGHT: f32 = 230.0;
const MAX_LOG_ROWS: usize = 300;

// ---------------------------------------------------------------------------
// Góc nhìn Kết quả
// ---------------------------------------------------------------------------

pub fn render(state: &AppState, p: &Palette) -> impl IntoElement {
    match &state.run {
        ConvertRun::Idle => idle_card(p).into_any_element(),
        ConvertRun::Running(progress) => {
            let badge = widgets::badge(
                format!("Đang chạy {}/{}", progress.done, progress.total),
                p.info,
                p.info_wash,
            );
            run_view(
                progress.created,
                progress.skipped,
                progress.warnings,
                &progress.log,
                badge,
                p,
            )
            .into_any_element()
        }
        ConvertRun::Finished(report) => {
            let badge = if report.cancelled {
                widgets::badge("Đã hủy", p.warning, p.warning_wash)
            } else {
                widgets::badge("Ho