# peaLLC

Công cụ desktop hỗ trợ hậu kỳ dựng phim từ DaVinci Resolve, viết bằng Rust và GPUI Kit.
Hai việc chính, đều dựa trên các file timeline đã nạp:

1. Xuất file `.llc` cho LosslessCut từ những đoạn footage thực sự được dùng.
2. Tìm clip quay thừa và chuyển vào khu vực chờ xóa an toàn.

**Trạng thái: Chặng 3** (khung ứng dụng, nạp Timeline XML, toàn bộ tính năng Chuyển đổi LLC).
Toàn bộ dữ liệu đang là giả lập (`MOCK`), chưa có logic đọc/ghi file thật.

## Chạy thử

```bash
cargo run
```

Lần build đầu mất vài phút vì phải biên dịch GPUI. Cần Rust stable mới nhất
(`rustup update`) và công cụ build của hệ điều hành:

- Windows: Visual Studio Build Tools (workload "Desktop development with C++") và Windows SDK.
- macOS: Xcode bản đầy đủ (GPUI cần trình biên dịch Metal).
- Linux: các thư viện hệ thống mà GPUI yêu cầu (xem phần cài đặt trong tài liệu GPUI Kit).

`gpui-kit` được ghim đúng `=0.13.0` trong `Cargo.toml`. Thư viện này chưa 1.0 nên mỗi
bản 0.x có thể đổi API; chỉ nâng phiên bản khi sẵn sàng sửa code theo.

Cửa sổ mặc định 960x640 (nhỏ nhất 900x600); bố cục được căn để vừa vặn với kích thước này.

Thử ngay:

1. Kéo vài file vào cửa sổ (`.xml`, `.fcpxml`, `.drp` hợp lệ; file khác hiện cảnh báo), hoặc bấm
   "Chọn file…" (thêm file mẫu giả lập). Mỗi timeline hợp lệ có vài chục đến vài trăm clip giả lập.
2. Trang "Chuyển đổi LLC", tab **Cấu hình**: gõ khoảng an toàn (nhận cả dấu phẩy "0,5"), bật vài
   bộ lọc và đổi giá trị; rê chuột vào biểu tượng thông tin để đọc giải thích.
3. Tab **Xem trước**: mỗi clip là một dòng với thanh đoạn cắt; đổi khoảng an toàn hoặc bộ lọc rồi
   quay lại để thấy danh sách "Sẽ xuất" / "Bỏ qua" đổi theo ngay.
4. Bấm **Chuyển đổi** ở thanh dưới: tab **Kết quả** hiện tiến trình, số liệu và nhật ký (có dòng
   ghi đè và lỗi giả lập); bấm "Hủy" giữa chừng để thử; xong thì thử "Mở thư mục".
5. Tắt "Lưu cạnh file media gốc" mà chưa chọn thư mục để thấy nút Chuyển đổi bị khóa kèm lý do.

## Cấu trúc

```text
src/
├─ main.rs          khởi động: application, assets, theme, cửa sổ 960x640
├─ app.rs           AppRoot: giữ state, dispatch sự kiện, nhịp thời gian giả lập, ghép bố cục
├─ state.rs         DỮ LIỆU HIỂN THỊ (thuần Rust, không GPUI)
├─ events.rs        SỰ KIỆN TƯƠNG TÁC (UiEvent)
├─ plan.rs          kế hoạch xuất .llc: cộng khoảng an toàn, gộp đoạn, đánh giá bộ lọc (thuần Rust)
├─ controller.rs    xử lý sự kiện: cập nhật state, gọi backend (thuần Rust)
├─ backend/
│  ├─ mod.rs        trait `Backend`  ← ĐIỂM GHÉP BACKEND THẬT
│  └─ mock.rs       MockBackend + hộp thoại giả lập  ← xóa khi có backend thật
├─ theme.rs         bảng màu "Graphite & Pea" + áp vào theme GPUI Kit
└─ ui/              THÀNH PHẦN GIAO DIỆN
   ├─ mod.rs            `send` / `emit`: phát UiEvent từ giao diện
   ├─ source_panel.rs   cột trái: nạp Timeline XML dùng chung
   ├─ workspace.rs      cột phải: định tuyến theo trang, tiêu đề, dải nguồn dữ liệu
   ├─ convert/          trang Chuyển đổi LLC
   │  ├─ mod.rs           bố cục, hàng tab Cấu hình / Xem trước / Kết quả
   │  ├─ config.rs        khoảng an toàn, lưới bộ lọc 2x2, nơi lưu; các ô nhập số
   │  ├─ preview.rs       danh sách xem trước với thanh đoạn cắt
   │  └─ result.rs        kết quả, nhật ký, thanh hành động (nút Chuyển đổi)
   ├─ page_bar.rs       thanh chuyển trang + trạng thái (đáy cửa sổ)
   ├─ widgets.rs        mảnh nhỏ dùng lại (logo, badge, thẻ, biểu tượng thông tin...)
   └─ icons.rs          icon SVG nhúng sẵn
```

Luồng dữ liệu một chiều:

```text
thao tác ─▶ UiEvent ─▶ AppRoot::dispatch ─▶ Controller::handle ─┬▶ Backend (trait)
                                                                └▶ AppState
AppRoot::render đọc AppState ─▶ ui::* dựng giao diện
```

Phần xem trước: `plan::build` chạy ở mỗi lần vẽ, đọc `ClipFacts` (dữ kiện từ backend) cùng
`ConvertSettings` rồi trả về quyết định cho từng clip. Đây là quy tắc của ứng dụng nên giữ
nguyên khi nối backend thật; backend chỉ cần cung cấp `ClipFacts` đúng.

Ô nhập số: `ConvertInputs` giữ các `InputState` của GPUI Kit (bộ đệm soạn thảo, chỉ thuộc về
giao diện). Gõ xong thì `watch` đổi chữ thành số và phát `UiEvent::SetExtend` hoặc
`UiEvent::SetFilterValue`; giá trị chuẩn nằm ở `AppState.convert`. Mỗi ô được bọc trong khung
có bề rộng cố định (`number_field`) để các ô luôn bằng nhau và thẳng hàng.

Kích thước các cột trong lưới bộ lọc là các hằng số ở cuối `ui/convert/config.rs`
(`NAME_WIDTH`, `FIELD_WIDTH`, `CONTROL_WIDTH`, `TILE_MIN_WIDTH`) nếu cần chỉnh cho khớp với
phông chữ của máy bạn.

## Điểm ghép backend

Tìm nhanh bằng `grep -rnE "BACKEND|OS-HOOK|MOCK|STAGE" src`.

| Nhãn      | Ở đâu                                          | Việc cần làm                                                              |
|-----------|-------------------------------------------------|---------------------------------------------------------------------------|
| `BACKEND` | `backend/mod.rs`, `Backend::inspect_timeline`   | Đọc FCP7 XML / FCPXML / DRP, trả `ClipFacts` của từng clip                |
| `BACKEND` | `backend/mod.rs`, `Backend::export_llc`         | Ghi file `.llc` thật; báo `Overwrote` nếu file đã tồn tại                 |
| `BACKEND` | `app.rs`, `AppRoot::new`                        | Đổi `MockBackend` thành backend thật (một dòng)                           |
| `BACKEND` | `app.rs`, `start_ticker`                        | Bỏ vòng lặp nhịp thời gian; chạy ghi file ở tác vụ nền và phát `UiEvent` |
| `BACKEND` | `controller.rs`, `add_timelines`                | Chạy nền và dùng `TimelineStatus::Reading` nếu file nặng                  |
| `BACKEND` | `plan.rs`, `llc_file_name`                      | Kiểm tra quy ước tên `<tên>-proj.llc` với bản LosslessCut bạn dùng        |
| `OS-HOOK` | `app.rs`, `dispatch(PickTimelines)`             | Thay file mẫu bằng hộp thoại chọn file của hệ điều hành                  |
| `OS-HOOK` | `app.rs`, `dispatch(PickOutputDir)`             | Thay thư mục mẫu bằng hộp thoại chọn thư mục                              |
| `OS-HOOK` | `controller.rs`, `OpenOutputDir`                | Mở thư mục bằng trình quản lý file của hệ điều hành                       |
| `MOCK`    | `backend/mock.rs`                               | Xóa khi đã có backend thật                                                |
| `STAGE`   | `ui/workspace.rs`, `cleanup_view`               | Thay bằng giao diện thật của Chặng 4-5                                    |
| `STAGE`   | `ui/convert/preview.rs`                         | Danh sách chưa ảo hóa (tối đa 300 dòng); dùng danh sách ảo hóa ở Chặng 5  |

## Lộ trình

1. **Nền tảng và nguồn Timeline XML** (xong).
2. **Chuyển đổi LLC, cấu hình** (xong): khoảng an toàn, 4 bộ lọc loại trừ kèm huy hiệu số bộ lọc đang bật, nơi lưu file `.llc`.
3. **Chuyển đổi LLC, xem trước và kết quả** (xong): bố cục ngang cho bộ lọc, danh sách xem trước với thanh đoạn cắt, nút Chuyển đổi nhiều trạng thái, tiến trình, nhật ký, nút mở thư mục.
4. **Dọn dẹp clip, chọn thư mục và quét**: danh sách thư mục rà soát (cảnh báo trùng cha-con), nút Quét và so sánh có tiến trình.
5. **Dọn dẹp clip, xem trước và di chuyển**: danh sách clip thừa ảo hóa cho hàng nghìn file, ghép file đi kèm (sidecar), chọn/bỏ chọn, tìm nhanh, cảnh báo khi tỷ lệ "chưa dùng" quá cao, bước xác nhận, di chuyển vào `_ChuaSuDung`, nút mở thư mục.
6. **Hoàn thiện**: ghi nhớ thiết lập (khoảng an toàn, bộ lọc, nơi lưu), thông báo, hộp thoại xác nhận, phím tắt, trạng thái lỗi/trống, nối backend thật.
