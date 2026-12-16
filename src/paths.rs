//! Tiện ích đường dẫn thuần Rust: so khớp file/thư mục không phụ thuộc cách viết hoa thường
//! hay kiểu dấu gạch (`\` hay `/`), vì đường dẫn trong XML và đường dẫn quét được thường
//! khác kiểu nhau (ví dụ XML ghi `D:\Footage\A.mov`, hộp thoại trả về `d:/footage/a.mov`).

use std::path::Path;

/// Dạng chuẩn để so sánh: chữ thường, dùng dấu `/`, bỏ dấu `/` ở cuối.
pub fn normalize(path: &Path) -> String {
    let mut text = path.to_string_lossy().replace('\\', "/").to_lowercase();
    while text.len() > 1 && text.ends_with('/') {
        text.pop();
    }
    text
}

/// Tên file viết thường (không kèm thư mục); rỗng nếu đường dẫn không có tên file.
pub fn file_name_lower(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// `parent` có phải thư mục tổ tiên thật sự của `child` không (không tính chính nó)?
pub fn is_ancestor(parent: &Path, child: &Path) -> bool {
    let parent = normalize(parent);
    let child = normalize(child);
    child.len() > parent.len()
        && child.starts_with(&parent)
        && child.as_bytes()[parent.len()] == b'/'
}
