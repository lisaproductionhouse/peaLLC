//! Chuyển một clip cùng các file đi kèm vào thư mục `_ChuaSuDung`.
//!
//! Quy tắc an toàn (theo `Backend::move_to_holding`):
//! - Không bao giờ xóa file của người dùng. Bản gốc chỉ được bỏ sau khi bản sao đã đủ dữ liệu.
//! - Không ghi đè: đích đã có thì cả cụm file nhận thêm hậu tố " (2)", " (3)"...
//! - Được cả hoặc không: một file lỗi thì đưa các file đã chuyển về chỗ cũ.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::state::MoveItem;

/// Chuyển mọi file của một clip (`items[0]` là clip chính).
pub fn move_clip(items: &[MoveItem]) -> Result<(), String> {
    for item in items {
        if !item.from.is_file() {
            return Err(format!("không còn thấy file {}", item.from.display()));
        }
    }

    let targets = free_targets(items)?;
    let mut moved: Vec<(&Path, &Path)> = Vec::new();
    for (item, target) in items.iter().zip(&targets) {
        if let Err(reason) = move_file(&item.from, target) {
            return Err(roll_back(&moved, reason));
        }
        moved.push((&item.from, target));
    }
    Ok(())
}

fn occupied(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

/// Đích cho từng file. Có đích đã tồn tại thì CẢ CỤM nhận cùng một hậu tố ngay sau tên clip, để
/// file đi kèm vẫn ghép đúng với clip của nó.
fn free_targets(items: &[MoveItem]) -> Result<Vec<PathBuf>, String> {
    let clip_stem = items
        .first()
        .and_then(|item| item.to.file_stem())
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();

    for attempt in 1..1000 {
        let targets: Vec<PathBuf> = items
            .iter()
            .map(|item| with_suffix(&item.to, &clip_stem, attempt))
            .collect();
        if targets.iter().all(|target| !occupied(target)) {
            return Ok(targets);
        }
    }
    Err("thư mục chờ xóa đã có quá nhiều file trùng tên".to_string())
}

/// `C5560M01.XML` với tên clip `C5560`, lần thử 2 -> `C5560 (2)M01.XML`.
fn with_suffix(path: &Path, clip_stem: &str, attempt: u32) -> PathBuf {
    if attempt == 1 {
        return path.to_path_buf();
    }
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let split = match name.get(..clip_stem.len()) {
        Some(head) if !clip_stem.is_empty() && head.to_lowercase() == clip_stem.to_lowercase() => {
            clip_stem.len()
        }
        _ => name.rfind('.').unwrap_or(name.len()),
    };
    path.with_file_name(format!("{} ({attempt}){}", &name[..split], &name[split..]))
}

/// Chuyển một file mà không ghi đè: cùng ổ đĩa thì đổi tên, khác ổ thì sao chép rồi mới bỏ gốc.
fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    if occupied(to) {
        return Err(format!("đích {} đã tồn tại", to.display()));
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("không tạo được thư mục {}: {e}", parent.display()))?;
    }
    match fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::CrossesDevices => copy_then_remove(from, to),
        Err(e) => Err(e.to_string()),
    }
}

/// Khác ổ đĩa: sao chép sang file tạm, kiểm tra đủ dung lượng, đổi thành tên đích, rồi mới bỏ
/// bản gốc. Tắt máy giữa chừng thì bản gốc vẫn còn nguyên.
fn copy_then_remove(from: &Path, to: &Path) -> Result<(), String> {
    let mut partial_name = to.file_name().unwrap_or_default().to_os_string();
    partial_name.push(".peallc-part");
    let partial = to.with_file_name(partial_name);

    let copied = copy_verified(from, &partial)
        .and_then(|()| fs::rename(&partial, to).map_err(|e| e.to_string()));
    if let Err(reason) = copied {
        let _ = fs::remove_file(&partial);
        return Err(reason);
    }

    if let Err(e) = fs::remove_file(from) {
        // Bản gốc vẫn nguyên, nên bỏ bản sao vừa tạo để không còn hai bản.
        let _ = fs::remove_file(to);
        return Err(format!("không bỏ được bản gốc: {e}"));
    }
    Ok(())
}

fn copy_verified(from: &Path, to: &Path) -> Result<(), String> {
    let source = fs::metadata(from).map_err(|e| e.to_string())?;
    fs::copy(from, to).map_err(|e| format!("không sao chép được: {e}"))?;

    // Giữ ngày sửa của file gốc. File chỉ đọc thì không mở ghi được, bỏ qua bước này.
    if let Ok(copy) = fs::OpenOptions::new().write(true).open(to) {
        copy.sync_all().map_err(|e| format!("không ghi được bản sao: {e}"))?;
        if let Ok(modified) = source.modified() {
            let _ = copy.set_modified(modified);
        }
    }

    let copied = fs::metadata(to).map_err(|e| e.to_string())?.len();
    if copied != source.len() {
        return Err(format!("bản sao thiếu dữ liệu ({copied}/{} byte)", source.len()));
    }
    Ok(())
}

/// Đưa các file đã chuyển về chỗ cũ; trả về lý do lỗi (kèm những file không đưa về được).
fn roll_back(moved: &[(&Path, &Path)], reason: String) -> String {
    let stuck: Vec<String> = moved
        .iter()
        .rev()
        .filter(|(original, current)| move_file(current, original).is_err())
        .map(|(_, current)| current.display().to_string())
        .collect();

    if stuck.is_empty() {
        reason
    } else {
        format!("{reason}. Chưa đưa được về chỗ cũ: {}", stuck.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("peallc_move_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn item(from: PathBuf, to: PathBuf) -> MoveItem {
        MoveItem { from, to }
    }

    #[test]
    fn moves_clip_and_sidecar_into_subfolders() {
        let root = temp_dir("ok");
        fs::create_dir_all(root.join("Day1")).unwrap();
        fs::write(root.join("Day1/a.mp4"), b"video").unwrap();
        fs::write(root.join("Day1/aM01.XML"), b"meta").unwrap();
        let target = root.join("_ChuaSuDung/Day1");

        move_clip(&[
            item(root.join("Day1/a.mp4"), target.join("a.mp4")),
            item(root.join("Day1/aM01.XML"), target.join("aM01.XML")),
        ])
        .unwrap();

        assert!(target.join("a.mp4").is_file() && target.join("aM01.XML").is_file());
        assert!(!root.join("Day1/a.mp4").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn never_overwrites_and_keeps_the_pair_together() {
        let root = temp_dir("suffix");
        let target = root.join("_ChuaSuDung");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("C1.mp4"), b"cu").unwrap();
        fs::write(root.join("C1.mp4"), b"moi").unwrap();
        fs::write(root.join("C1M01.XML"), b"meta").unwrap();

        move_clip(&[
            item(root.join("C1.mp4"), target.join("C1.mp4")),
            item(root.join("C1M01.XML"), target.join("C1M01.XML")),
        ])
        .unwrap();

        assert_eq!(fs::read(target.join("C1.mp4")).unwrap(), b"cu");
        assert_eq!(fs::read(target.join("C1 (2).mp4")).unwrap(), b"moi");
        assert!(target.join("C1 (2)M01.XML").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn puts_files_back_when_one_of_them_fails() {
        let root = temp_dir("rollback");
        fs::write(root.join("a.mp4"), b"video").unwrap();
        fs::write(root.join("a.thm"), b"thumb").unwrap();
        fs::write(root.join("blocker"), b"not a folder").unwrap();

        let result = move_clip(&[
            item(root.join("a.mp4"), root.join("hold/a.mp4")),
            item(root.join("a.thm"), root.join("blocker/a.thm")),
        ]);

        assert!(result.is_err());
        assert!(root.join("a.mp4").is_file() && root.join("a.thm").is_file());
        assert!(!root.join("hold/a.mp4").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn refuses_when_a_file_is_already_gone() {
        let root = temp_dir("gone");
        fs::write(root.join("a.mp4"), b"video").unwrap();

        let result = move_clip(&[
            item(root.join("a.mp4"), root.join("hold/a.mp4")),
            item(root.join("missing.thm"), root.join("hold/missing.thm")),
        ]);

        assert!(result.is_err());
        assert!(root.join("a.mp4").is_file());
        let _ = fs::remove_dir_all(&root);
    }
}
