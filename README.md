# peaLLC

Công cụ desktop hỗ trợ hậu kỳ dựng phim từ DaVinci Resolve, viết bằng Rust và GPUI Kit.
Hai việc chính, đều dựa trên các file timeline đã nạp:

1. Xuất file `.llc` cho LosslessCut từ những đoạn footage thực sự được dùng.
2. Tìm clip quay thừa và chuyển vào khu vực chờ xóa an toàn.

**Trạng thái: Chặng 4** (khung ứng dụng, nạp Timeline XML, toàn bộ Chuyển đổi LLC, và phần chọn
thư mục + quét của Dọn dẹp clip). Toàn bộ dữ liệu đang là giả lập (`MOCK`), chưa có logic
đọc/ghi file thật.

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
   "Chọn file…" (thêm file mẫu giả lập). Mỗi timeline hợp lệ dùng một phần của "ổ footage" giả lập
   (khoảng 400 file); cùng một file dùng ở nhiều timeline được gộp lại.
2. Trang **Chuyển đổi LLC**: tab Cấu hình, Xem trước, rồi bấm Chuyển đổi ở thanh dưới (xem Kết quả).
3. Trang **Dọn dẹp clip**, tab Thư mục: bấm "Thêm thư mục…" vài lần (xoay vòng ba thư mục footage,
   rồi hai thư mục cố tình lồng vào chúng để thấy cảnh báo cha-con). Bấm "Quét và so sánh" để xem
   tiến trình và tóm tắt. Nạp ít timeline thì hơn một nửa file bị đánh dấu chưa dùng, sẽ hiện cảnh
   báo nổi bật nhắc kiểm tra đã nạp đủ XML.
4. Thử thêm/xóa timeline sau khi quét: kết quả quét cũ bị bỏ vì không còn đúng.
5. Thả một thư mục thật vào cửa sổ khi đang ở trang Dọn dẹp clip: nó được thêm làm thư mục rà soát.

## Cấu trúc

```text
src/
├─ main.rs          khởi động: application, assets, theme, cửa sổ 960x640
├─ app.rs           AppRoot: giữ state, dispatch sự kiện, nhịp thời gian giả lập, ghép bố cục
├─ state.rs         DỮ LIỆU HIỂN THỊ (thuần Rust, không GPUI)
├─ events.rs        SỰ KIỆN TƯƠNG TÁC (UiEvent)
├─ plan.rs          kế hoạch xuất .llc: gộp clip, cộng khoảng an toàn, gộp đoạn, đánh giá bộ lọc
├─ cleanup.rs       logic dọn dẹp: thư mục lồng nhau, chuẩn bị quét, đối chiếu clip đã dùng
├─ paths.rs         so khớp đường dẫn không phụ thuộc hoa/thường và kiểu dấu gạch
├─ controller.rs    xử lý sự kiện: cập nhật state, gọi backend
├─ backend/
│  ├─ mod.rs        trait `Backend`  ← ĐIỂM GHÉP BACKEND THẬT
│  └─ mock.rs       MockBackend: "ổ footage" giả lập + hộp thoại giả lập  ← xóa khi có backend thật
├─ theme.rs         bảng màu "Graphite & Pea" + áp vào theme GPUI Kit
└─ ui/              THÀNH PHẦN GIAO DIỆN
   ├─ mod.rs            `send` / `emit`: phát UiEvent từ giao diện
   ├─ source_panel.rs   cột trái: nạp Timeline XML dùng chung
   ├─ workspace.rs      cột phải: định tuyến theo trang, tiêu đề, hàng tab, dải nguồn dữ liệu
   ├─ convert/          trang Chuyển đổi LLC
   │  ├─ mod.rs           bố cục, hàng tab Cấu hình / Xem trước / Kết quả
   │  ├─ config.rs        khoảng an toàn, lưới bộ lọc 2x2, nơi lưu; các ô nhập số
   │  ├─ preview.rs       danh sách xem trước với thanh đoạn cắt
   │  └─ result.rs        kết quả, nhật ký, thanh hành động (nút Chuyển đổi)
   ├─ cleanup/          trang Dọn dẹp clip
   │  ├─ mod.rs           bố cục, hàng tab, thanh hành động (nút Quét và so sánh)
   │  └─ folders.rs       thư mục rà soát, cảnh báo lồng nhau, kết quả quét
   ├─ page_bar.rs       thanh chuyển trang + trạng thái (đáy cửa sổ)
   ├─ widgets.rs        mảnh nhỏ dùng lại (logo, badge, thẻ, tab, tiến trình, biểu tượng thông tin...)
   └─ icons.rs          icon SVG nhúng sẵn
```

Luồng dữ liệu một chiều:

```text
thao tác ─▶ UiEvent ─▶ AppRoot::dispatch ─▶ Controller::handle ─┬▶ Backend (trait)
                                                                └▶ AppState
AppRoot::render đọc AppState ─▶ ui::* dựng giao diện
```

Quy tắc ứng dụng nằm trong Rust thuần để giữ nguyên khi nối backend thật; backend chỉ cung cấp
dữ kiện:

- `plan.rs`: backend cung cấp `ClipFacts` (đoạn dùng, dung lượng, thời lượng, file gốc có tồn tại);
  `plan::build` quyết định xuất hay bỏ qua ở mỗi lần vẽ nên phần xem trước phản hồi ngay.
- `cleanup.rs`: backend cung cấp `MediaFile` của từng thư mục (`Backend::list_media`);
  `cleanup::advance` quyết định đã dùng hay chưa. Một file được coi là đã dùng nếu trùng đường
  dẫn HOẶC trùng tên file với một clip trên timeline. Khớp theo tên là cố ý thận trọng: thà bỏ
  sót một clip thừa còn hơn đánh dấu nhầm một clip đang dùng.

Ô nhập số: `ConvertInputs` giữ các `InputState` của GPUI Kit (bộ đệm soạn thảo, chỉ thuộc về
giao diện). Gõ xong thì `watch` đổi chữ thành số và phát `UiEvent`; giá trị chuẩn nằm ở
`AppState.convert`. Mỗi ô được bọc trong khung có bề rộng cố định (`number_field`).

Kích thước các cột trong lưới bộ lọc là các hằng số ở cuối `ui/convert/config.rs`
(`NAME_WIDTH`, `FIELD_WIDTH`, `CONTROL_WIDTH`, `TILE_MIN_WIDTH`) nếu cần chỉnh cho khớp với
phông chữ của máy bạn.

## Điểm ghép backend

Tìm nhanh bằng `grep -rnE "BACKEND|OS-HOOK|MOCK|STAGE" src`.

| Nhãn      | Ở đâu                                          | Việc cần làm                                                              |
|-----------|-------------------------------------------------|---------------------------------------------------------------------------|
| `BACKEND` | `backend/mod.rs`, `Backend::inspect_timeline`   | Đọc FCP7 XML / FCPXML / DRP, trả `ClipFacts` của từng clip                |
| `BACKEND` | `backend/mod.rs`, `Backend::export_llc`         | Ghi file `.llc` thật; báo `Overwrote` nếu file đã tồn tại                 |
| `BACKEND` | `backend/mod.rs`, `Backend::list_media`         | Duyệt thư mục, trả `MediaFile` kèm sidecar; bỏ qua `_ChuaSuDung`          |
| `BACKEND` | `app.rs`, `AppRoot::new`                        | Đổi `MockBackend` thành backend thật (một dòng)                           |
| `BACKEND` | `app.rs`, `start_ticker` / `start_scan_ticker`  | Bỏ vòng lặp nhịp thời gian; chạy việc nặng ở tác vụ nền và phát `UiEvent` |
| `BACKEND` | `controller.rs`, `add_timelines`                | Chạy nền và dùng `TimelineStatus::Reading` nếu file nặng                  |
| `BACKEND` | `plan.rs`, `llc_file_name`                      | Kiểm tra quy ước tên `<tên>-proj.llc` với bản LosslessCut bạn dùng        |
| `OS-HOOK` | `app.rs`, `dispatch(PickTimelines)`             | Thay file mẫu bằng hộp thoại chọn file của hệ điều hành                  |
| `OS-HOOK` | `app.rs`, `dispatch(PickOutputDir)`             | Thay thư mục mẫu bằng hộp thoại chọn thư mục                              |
| `OS-HOOK` | `app.rs`, `dispatch(PickScanFolder)`            | Thay thư mục mẫu bằng hộp thoại chọn thư mục (chọn được nhiều)            |
| `OS-HOOK` | `controller.rs`, `OpenOutputDir`                | Mở thư mục bằng trình quản lý file của hệ điều hành                       |
| `MOCK`    | `backend/mock.rs`                               | Xóa khi đã có backend thật                                                |
| `STAGE`   | `ui/cleanup/mod.rs`, hai hàm `*_placeholder`    | Thay bằng danh sách clip thừa và kết quả di chuyển của Chặng 5            |
| `STAGE`   | `ui/convert/preview.rs`                         | Danh sách chưa ảo hóa (tối đa 300 dòng); dùng danh sách ảo hóa ở Chặng 5  |

## Lộ trình

1. **Nền tảng và nguồn Timeline XML** (xong).
2. **Chuyển đổi LLC, cấu hình** (xong).
3. **Chuyển đổi LLC, xem trước và kết quả** (xong).
4. **Dọn dẹp clip, chọn thư mục và quét** (xong): danh sách thư mục rà soát (thêm/bỏ từng thư mục, thả thư mục vào cửa sổ, cảnh báo cha-con), nút Quét và so sánh có tiến trình, tóm tắt và cảnh báo khi tỷ lệ chưa dùng quá 50%.
5. **Dọn dẹp clip, xem trước và di chuyển**: danh sách clip thừa ảo hóa cho hàng nghìn file, ghép file đi kèm (sidecar) với clip chính, chọn/bỏ chọn, tìm nhanh, bước xác nhận, di chuyển vào `_ChuaSuDung` (giữ cấu trúc thư mục con), nút mở thư mục `_ChuaSuDung`.
6. **Hoàn thiện**: ghi nhớ thiết lập (khoảng an toàn, bộ lọc, nơi lưu), thông báo, phím tắt, trạng thái lỗi/trống, nối backend thật.
