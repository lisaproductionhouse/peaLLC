//! DỮ LIỆU HIỂN THỊ (view-model) của peaLLC.
//!
//! Module này là Rust thuần: không import GPUI, không đọc đĩa. Giao diện chỉ *đọc*
//! các struct ở đây; mọi thay đổi đi qua `Controller` (xem `controller.rs`).

use std::path::{Path, PathBuf};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Hai trang chính, chuyển bằng thanh ở đáy cửa sổ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Convert,
    Cleanup,
}

impl Page {
    pub const ALL: [Page; 2] = [Page::Convert, Page::Cleanup];

    pub fn element_id(self) -> &'static str {
        match self {
            Page::Convert => "page-convert",
            Page::Cleanup => "page-cleanup",
        }
    }

    /// Nhãn ngắn trên thanh chuyển trang.
    pub fn label(self) -> &'static str {
        match self {
            Page::Convert => "Chuyển đổi LLC",
            Page::Cleanup => "Dọn dẹp clip",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::Convert => "Chuyển đổi sang LosslessCut",
            Page::Cleanup => "Dọn dẹp clip không dùng",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Page::Convert => {
                "Tạo file .llc từ những đoạn footage thực sự được dùng trên timeline, \
                 để cắt gọn file gốc mà không giảm chất lượng."
            }
            Page::Cleanup => {
                "Đối chiếu thư mục footage gốc với các timeline đã nạp để tìm clip quay thừa, \
                 rồi chuyển chúng vào khu vực chờ xóa an toàn."
            }
        }
    }
}

/// Mã định danh của một timeline trong phiên làm việc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimelineId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimelineStatus {
    /// BACKEND: backend thật đặt trạng thái này khi đang đọc file nặng (chạy nền).
    #[allow(dead_code)]
    Reading,
    /// File hợp lệ, kèm số clip tìm thấy.
    Valid { clip_count: u32 },
    /// File không dùng được; `reason` là một dòng tiếng Việt hiển thị cho người dùng.
    Warning { reason: String },
}

/// Một file timeline đã nạp vào phiên làm việc.
#[derive(Clone, Debug)]
pub struct TimelineEntry {
    pub id: TimelineId,
    pub path: PathBuf,
    pub file_name: String,
    /// Phần mở rộng viết hoa để hiện làm nhãn: "XML", "FCPXML", "DRP"...
    pub kind: String,
    pub status: TimelineStatus,
}

impl TimelineEntry {
    pub fn new(id: TimelineId, path: PathBuf, status: TimelineStatus) -> Self {
        let file_name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        let kind = path
            .extension()
            .map(|ext| ext.to_string_lossy().to_uppercase())
            .unwrap_or_else(|| "FILE".to_string());

        Self {
            id,
            path,
            file_name,
            kind,
            status,
        }
    }
}

/// Sắc thái của một thông báo; giao diện quyết định màu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)] // `Danger` sẽ dùng từ các chặng sau (lỗi ghi file, lỗi quyền truy cập...).
pub enum Tone {
    Info,
    Success,
    Warning,
    Danger,
}

/// Dòng trạng thái hiện ở thanh dưới cùng.
#[derive(Clone, Debug)]
pub struct StatusMessage {
    pub tone: Tone,
    pub text: String,
}

impl StatusMessage {
    pub fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
        }
    }
}

/// Số liệu tổng hợp từ mọi timeline đã nạp ("gộp dữ liệu").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SourceSummary {
    pub total: usize,
    pub valid: usize,
    pub warnings: usize,
    pub clips: u32,
}

/// Toàn bộ trạng thái mà giao diện cần để vẽ.
pub struct AppState {
    pub page: Page,
    pub timelines: Vec<TimelineEntry>,
    pub status: StatusMessage,
    /// `true` khi đang chạy backend giả lập (hiện nhãn "Giả lập").
    pub mock_mode: bool,
    next_id: u64,
}

impl AppState {
    pub fn new(mock_mode: bool) -> Self {
        Self {
            page: Page::Convert,
            timelines: Vec::new(),
            status: StatusMessage::new(Tone::Info, "Sẵn sàng. Hãy nạp file timeline để bắt đầu."),
            mock_mode,
            next_id: 0,
        }
    }

    pub fn next_timeline_id(&mut self) -> TimelineId {
        self.next_id += 1;
        TimelineId(self.next_id)
    }

    pub fn has_path(&self, path: &Path) -> bool {
        self.timelines.iter().any(|entry| entry.path.as_path() == path)
    }

    pub fn summary(&self) -> SourceSummary {
        let mut summary = SourceSummary {
            total: self.timelines.len(),
            ..SourceSummary::default()
        };

        for entry in &self.timelines {
            match &entry.status {
                TimelineStatus::Valid { clip_count } => {
                    summary.valid += 1;
                    summary.clips += clip_count;
                }
                TimelineStatus::Warning { .. } => summary.warnings += 1,
                TimelineStatus::Reading => {}
            }
        }

        summary
    }
}
