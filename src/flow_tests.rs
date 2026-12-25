//! Kiểm thử cả luồng không cần GPUI: `Controller` + `effects::perform` + `RealBackend` trên file
//! thật trong thư mục tạm. Việc nặng chạy đồng bộ, đúng thứ tự `AppRoot` sẽ nhận kết quả.

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::backend::{Backend, RealBackend};
use crate::controller::Controller;
use crate::effects::{self, Effect};
use crate::events::UiEvent;
use crate::state::{
    AppState, ConvertRun, ExtendEdge, MoveRun, ScanRun, TimelineStatus,
};

struct App {
    state: AppState,
    controller: Controller,
    backend: Arc<dyn Backend>,
}

impl App {
    fn new() -> Self {
        let backend: Arc<dyn Backend> = Arc::new(RealBackend::new());
        let mut app = Self {
            state: AppState::new(false),
            controller: Controller::new(backend.clone()),
            backend,
        };
        app.send(UiEvent::DisableAllFilters);
        app.send(UiEvent::SetExtend(ExtendEdge::In, 0.0));
        app.send(UiEvent::SetExtend(ExtendEdge::Out, 0.0));
        app.send(UiEvent::SetSaveNextToSource(true));
        app
    }

    /// Gửi một sự kiện rồi chạy hết mọi việc nền mà nó sinh ra.
    fn send(&mut self, event: UiEvent) {
        let mut queue: VecDeque<Effect> = self.controller.handle(&mut self.state, event).into();
        while let Some(effect) = queue.pop_front() {
            if let Some(event) = effects::perform(effect, self.backend.as_ref()) {
                queue.extend(self.controller.handle(&mut self.state, event));
            }
        }
    }
}

/// Thư mục tạm riêng cho một test, tự xóa khi test kết thúc.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("peallc_flow_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("tạo thư mục tạm");
        Self(dir)
    }

    fn file(&self, relative: &str, content: &str) -> PathBuf {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().expect("có thư mục cha")).expect("tạo thư mục con");
        fs::write(&path, content).expect("ghi file thử");
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn pathurl(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let encoded = text.replace('%', "%25").replace(' ', "%20");
    let slash = if encoded.starts_with('/') { "" } else { "/" };
    format!("file://localhost{slash}{encoded}")
}

/// Timeline FCP7 XML tối giản, 25 fps; mỗi phần tử là (file media, khung vào, khung ra).
fn timeline_xml(clips: &[(&Path, u32, u32)]) -> String {
    let rate = "<rate><timebase>25</timebase><ntsc>FALSE</ntsc></rate>";
    let items: String = clips
        .iter()
        .enumerate()
        .map(|(index, (media, frame_in, frame_out))| {
            let name = media.file_name().expect("có tên file").to_string_lossy();
            format!(
                "<clipitem id=\"c{index}\"><name>{name}</name>{rate}\
                 <in>{frame_in}</in><out>{frame_out}</out>\
                 <file id=\"f{index}\"><name>{name}</name>{rate}<duration>250</duration>\
                 <pathurl>{}</pathurl></file></clipitem>",
                pathurl(media)
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><!DOCTYPE xmeml><xmeml version=\"5\">\
         <sequence>{rate}<media><video><track>{items}</track></video></media></sequence></xmeml>"
    )
}

#[test]
fn two_timelines_become_one_llc_next_to_the_source() {
    let scratch = Scratch::new("convert");
    let media = scratch.file("footage/A 001.mp4", "video");
    let first = scratch.file("a.xml", &timeline_xml(&[(&media, 25, 50)]));
    let second = scratch.file("b.xml", &timeline_xml(&[(&media, 100, 150)]));

    let mut app = App::new();
    app.send(UiEvent::DropPaths(vec![first, second]));
    assert!(app
        .state
        .timelines
        .iter()
        .all(|entry| entry.status == TimelineStatus::Valid { clip_count: 1 }));

    app.send(UiEvent::StartConvert);

    let ConvertRun::Finished(report) = &app.state.run else {
        panic!("chưa chuyển đổi xong");
    };
    assert_eq!((report.total, report.created, report.warnings), (1, 1, 0));

    let llc = fs::read_to_string(scratch.0.join("footage/A 001-proj.llc")).expect("có file .llc");
    assert!(llc.contains("mediaFileName: 'A 001.mp4',"));
    assert_eq!(llc.matches("start:").count(), 2);
    assert!(llc.contains("start: 1.0,") && llc.contains("end: 2.0,"));
    assert!(llc.contains("start: 4.0,") && llc.contains("end: 6.0,"));
}

#[test]
fn same_named_clips_get_their_own_subfolder_in_the_output_folder() {
    let scratch = Scratch::new("same_name");
    let first = scratch.file("footage/Card1/CLIP/C0001.mp4", "video");
    let second = scratch.file("footage/Card2/CLIP/C0001.mp4", "video");
    let xml = scratch.file(
        "a.xml",
        &timeline_xml(&[(&first, 25, 50), (&second, 100, 150)]),
    );
    let out = scratch.0.join("out");
    fs::create_dir(&out).expect("tạo thư mục xuất");

    let mut app = App::new();
    app.send(UiEvent::SetSaveNextToSource(false));
    app.send(UiEvent::SetOutputDir(Some(out.clone())));
    app.send(UiEvent::DropPaths(vec![xml]));
    app.send(UiEvent::StartConvert);

    let ConvertRun::Finished(report) = &app.state.run else {
        panic!("chưa chuyển đổi xong");
    };
    assert_eq!((report.total, report.created, report.warnings), (2, 2, 0));
    assert_eq!(report.common_dir.as_deref(), Some(out.as_path()));
    let log: Vec<&str> = report.log.iter().map(|line| line.text.as_str()).collect();
    assert!(log.contains(&"Trùng tên C0001-proj.llc: lưu vào thư mục con Card1, Card2"), "{log:?}");
    assert!(log.contains(&"Đã tạo Card2/C0001-proj.llc"), "{log:?}");

    let one = fs::read_to_string(out.join("Card1/C0001-proj.llc")).expect("có file Card1");
    let two = fs::read_to_string(out.join("Card2/C0001-proj.llc")).expect("có file Card2");
    assert!(one.contains("start: 1.0,") && two.contains("start: 4.0,"));
    assert!(!out.join("C0001-proj.llc").exists());
}

#[test]
fn cancel_finishes_the_current_file_and_stops() {
    let scratch = Scratch::new("cancel");
    let first = scratch.file("footage/A.mp4", "video");
    let second = scratch.file("footage/B.mp4", "video");
    let xml = scratch.file(
        "a.xml",
        &timeline_xml(&[(&first, 0, 25), (&second, 0, 25)]),
    );

    let mut app = App::new();
    app.send(UiEvent::DropPaths(vec![xml]));

    let mut effects = app
        .controller
        .handle(&mut app.state, UiEvent::StartConvert);
    let in_flight = effects.pop().expect("có việc ghi file đầu tiên");
    app.send(UiEvent::CancelConvert);
    let done = effects::perform(in_flight, app.backend.as_ref()).expect("có kết quả");
    app.send(done);

    let ConvertRun::Finished(report) = &app.state.run else {
        panic!("chưa kết thúc sau khi hủy");
    };
    assert!(report.cancelled);
    assert_eq!(report.created, 1);
    assert!(scratch.0.join("footage/A-proj.llc").exists());
    assert!(!scratch.0.join("footage/B-proj.llc").exists());
}

#[test]
fn unused_files_move_to_holding_with_their_companions() {
    let scratch = Scratch::new("cleanup");
    let used = scratch.file("footage/A.mp4", "video");
    let used_project = scratch.file("footage/A-proj.llc", "{}");
    let unused = scratch.file("footage/day2/B.mp4", "video");
    let sidecar = scratch.file("footage/day2/B.xml", "<meta/>");
    let project = scratch.file("footage/day2/B-proj.llc", "{}");
    let poster = scratch.file("footage/day2/poster.jpg", "ảnh");
    let note = scratch.file("footage/day2/note.txt", "ghi chú");
    // Timeline đang nạp nằm ngay trong thư mục rà soát thì không bị đề xuất.
    let xml = scratch.file("footage/timeline.xml", &timeline_xml(&[(&used, 0, 25)]));
    // Tên file này khớp kiểu "đi kèm" của B.mp4 nhưng là timeline đang nạp nên vẫn ở lại.
    let second = scratch.file("footage/day2/B_cut.xml", &timeline_xml(&[(&used, 25, 50)]));
    let footage = scratch.0.join("footage");

    let mut app = App::new();
    app.send(UiEvent::DropPaths(vec![xml.clone(), second.clone()]));
    app.send(UiEvent::AddScanFolders(vec![footage.clone()]));
    app.send(UiEvent::StartScan);

    let ScanRun::Finished(report) = &app.state.scan else {
        panic!("chưa quét xong");
    };
    let names: Vec<&str> = report.unused.iter().map(|clip| clip.name.as_str()).collect();
    assert_eq!(names, ["B.mp4", "note.txt", "poster.jpg"]);
    assert_eq!((report.scanned, report.used, report.media_scanned), (5, 2, 3));
    assert_eq!(report.unused[0].sidecars.len(), 2);
    assert!((report.unused_ratio() - 2.0 / 3.0).abs() < 1e-9);

    app.send(UiEvent::RequestMove);
    app.send(UiEvent::ConfirmMove);

    let MoveRun::Finished(report) = &app.state.move_run else {
        panic!("chưa di chuyển xong");
    };
    assert_eq!((report.moved, report.moved_files, report.failed), (3, 5, 0));
    for name in ["B.mp4", "B.xml", "B-proj.llc", "poster.jpg", "note.txt"] {
        assert!(footage.join("_ChuaSuDung/day2").join(name).exists(), "{name}");
    }
    for gone in [&unused, &sidecar, &project, &poster, &note] {
        assert!(!gone.exists(), "{}", gone.display());
    }
    assert!(used.exists() && used_project.exists() && xml.exists() && second.exists());
}

#[test]
fn every_frame_of_a_used_image_sequence_stays() {
    let scratch = Scratch::new("sequence");
    let range = scratch.0.join("footage/vfx/shot.[0001-0003].exr");
    let first_frame = scratch.file("footage/plate/plate_0001.dpx", "khung");
    for frame in 1..=3 {
        scratch.file(&format!("footage/vfx/shot.{frame:04}.exr"), "khung");
    }
    scratch.file("footage/vfx/shot.0009.exr", "khung");
    scratch.file("footage/plate/plate_0002.dpx", "khung");
    scratch.file("footage/plate/other_0001.dpx", "khung");
    let xml = scratch.file(
        "a.xml",
        &timeline_xml(&[(&range, 0, 3), (&first_frame, 0, 2)]),
    );

    let mut app = App::new();
    app.send(UiEvent::DropPaths(vec![xml]));
    app.send(UiEvent::AddScanFolders(vec![scratch.0.join("footage")]));
    app.send(UiEvent::StartScan);

    let ScanRun::Finished(report) = &app.state.scan else {
        panic!("chưa quét xong");
    };
    let names: Vec<&str> = report.unused.iter().map(|clip| clip.name.as_str()).collect();
    assert_eq!(names, ["other_0001.dpx", "shot.0009.exr"]);
    assert_eq!((report.scanned, report.used), (7, 5));
}

#[test]
fn unreadable_timelines_say_why_and_conversion_waits_for_reading() {
    let scratch = Scratch::new("errors");
    let drp = scratch.file("project.drp", "");
    let broken = scratch.file("broken.xml", "<xmeml><sequence>");

    let mut app = App::new();
    let effects = app
        .controller
        .handle(&mut app.state, UiEvent::DropPaths(vec![drp, broken]));

    // Chưa đọc xong thì không cho chuyển đổi.
    assert!(app
        .controller
        .handle(&mut app.state, UiEvent::StartConvert)
        .is_empty());
    assert_eq!(app.state.status.text, "Đang đọc timeline, vui lòng đợi");

    for effect in effects {
        let event = effects::perform(effect, app.backend.as_ref()).expect("có kết quả");
        app.send(event);
    }
    let reasons: Vec<&str> = app
        .state
        .timelines
        .iter()
        .map(|entry| match &entry.status {
            TimelineStatus::Warning { reason } => reason.as_str(),
            _ => "",
        })
        .collect();
    assert_eq!(reasons, ["Chưa đọc được .drp", "File XML bị lỗi cú pháp"]);
}
