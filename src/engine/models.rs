/// Một khoảng thời gian (đã áp dụng padding "Extension In/Out") trích xuất
/// từ một `<clipitem>` trong Timeline XML, gắn với tên file media nguồn.
///
/// `source_path` là `<pathurl>` gốc (nếu đọc được) của file vật lý — dùng để
/// PHÁT HIỆN trường hợp hai clip TRÙNG TÊN nhưng thực chất là hai file khác
/// nhau nằm ở hai đường dẫn khác nhau (dễ xảy ra hơn khi gộp nhiều file XML
/// từ nhiều dự án/timeline khác nhau), không dùng cho phép tính thời gian.
///
/// `file_duration_seconds` là tổng thời lượng GỐC của file media (đọc từ
/// `<file><duration>` + `<file><rate>`, tính theo FPS GỐC của file — khác
/// với `<in>`/`<out>` vốn tính theo FPS clipitem) — dùng cho bộ lọc "% thời
/// lượng đã dùng" ở bước xuất `.llc`, không ảnh hưởng tới việc tính điểm cắt.
#[derive(Debug, Clone)]
pub struct ClipInterval {
    pub file_name: String,
    pub start: f64,
    pub end: f64,
    pub source_path: Option<String>,
    pub file_duration_seconds: Option<f64>,
}

/// Thông tin về một file media nguồn, lấy từ thẻ `<file>` trong XML.
///
/// `pathurl` (nếu có) là tín hiệu quan trọng nhất để phân biệt media thật
/// (có đường dẫn tới file vật lý trên ổ đĩa) với các đối tượng "giả"
/// như Adjustment Layer, Slug, Generator, Color Matte... (không có `<pathurl>`).
///
/// `native_fps` là FPS GỐC của file vật lý (đọc từ `<file><rate>`) — CHỈ dùng
/// để hiển thị/so sánh thông tin cho người dùng, KHÔNG dùng để quy đổi
/// `<in>`/`<out>` sang giây (xem giải thích chi tiết trong `xml_parser.rs`).
///
/// `duration_seconds` là tổng thời lượng GỐC của file (từ `<file><duration>`,
/// tính theo `native_fps`) — dùng cho bộ lọc "% thời lượng đã dùng".
#[derive(Debug, Clone)]
pub struct FileInfo {
    pub name: String,
    pub native_fps: f64,
    pub pathurl: Option<String>,
    pub duration_seconds: Option<f64>,
}
