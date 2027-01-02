Tiếng Việt · [English](README.en.md)

<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:064e3b,55:0f766e,100:c9a227&height=190&section=header&text=qdash&fontSize=56&fontColor=ffffff&fontAlignY=36&desc=Trang%20ch%E1%BB%A7%20QHome%20%C2%B7%20nh%E1%BA%B9%20m%C3%A0%20v%E1%BA%ABn%20%C4%91%E1%BA%B9p&descSize=18&descAlignY=58" width="100%" alt="qdash · trang chủ QHome, nhẹ mà vẫn đẹp" />

**qdash** là trang chủ web của QHome, giúp cả nhà xem giờ, lịch âm, thời tiết, giá, tin và mở mọi ứng dụng từ một chỗ. Viết bằng Rust, đóng gói thành một file chạy, hai ngôn ngữ Việt và Anh.

[![Mở web](https://img.shields.io/badge/M%E1%BB%9F_web-qhome.cloud-0f766e?style=for-the-badge)](https://qhome.cloud/)
[![Rust](https://img.shields.io/badge/Rust-axum-8a1c12?style=for-the-badge&logo=rust&logoColor=white)](#-kỹ-thuật-nổi-bật)
[![Phát hành](https://img.shields.io/github/v/release/mquan1192/qdash?style=for-the-badge&label=b%E1%BA%A3n&color=0f766e)](https://github.com/mquan1192/qdash/releases)
[![Giấy phép](https://img.shields.io/badge/Gi%E1%BA%A5y_ph%C3%A9p-Apache_2.0-555?style=for-the-badge)](LICENSE)

<img src="docs/anh/demo.webp" width="270" alt="Ảnh động: mở trang ngày Tết trên điện thoại rồi vuốt xuống" />
<img src="docs/anh/demo-toi.webp" width="270" alt="Ảnh động: tìm Tết bằng chữ không dấu rồi đổi sang giao diện tối" />

<sub>Trang chạy thật trên khung điện thoại, dữ liệu mẫu, đồng hồ đặt vào mùng Một Tết 2027.</sub>

</div>

## ✨ Dùng để làm gì

| | |
|---|---|
| 🚪 **Một cửa cho cả nhà** | Mọi ứng dụng QHome và tiện ích trên một trang, kèm trạng thái đang chạy hay ngừng. |
| 📅 **Lịch Việt** | Âm lịch, can chi, tiết khí, ngày lễ, giờ hoàng đạo; bấm một ngày bất kỳ để xem ngày tốt xấu. |
| 📈 **Liếc một cái là biết** | Thời tiết, tỷ giá, giá vàng, giá xăng, tin trong nước và thế giới. |
| 🫧 **Kính lỏng** | Thanh trên, bảng nổi và thấu kính trên ứng dụng là kính thật, mép bẻ cong hình trên Chrome và Edge; máy yếu tự về kính đơn giản. |
| 🔠 **Dễ nhìn** | Trên máy tính mỗi nhóm một thẻ, các thẻ gom vào giữa và chừa chỗ cho cảnh nền; nút "Chữ to" (`A+`), cả trên điện thoại, phóng to chữ, biểu tượng. Lựa chọn chữ to và sáng tối dùng chung với các trang QHome khác. |
| 🐐 **Có hồn** | Trang trí theo dịp lễ. Cuối trang, ban ngày là Việt Nam từ ruộng bậc thang Tây Bắc tới Sài Gòn, ban đêm là ngôi nhà giữa ruộng vườn. Người đăng nhập QHome có linh thú con giáp riêng (có từ 1.9.0, mặc định tắt). |

## 🧠 Kỹ thuật nổi bật

| Bài toán | Cách làm | Kết quả đo được | Mã nguồn |
|---|---|---|---|
| 🚀 **Mở là thấy** | Máy chủ dựng sẵn HTML; dữ liệu do tác vụ nền lấy, người xem không chờ nguồn ngoài | Lúc mở: JS 8,5 KB, CSS 33 KB, phông 26,6 KB (gzip). Trả trang p95 0,4 ms [¹] | [`hub.rs`](crates/qdash-data/src/hub.rs) |
| 🦀 **Chạy gọn** | Một file chạy, có sẵn toàn bộ file web bên trong | File 13,3 MB; RAM khoảng 12 MB, đỉnh 17,5 MB khi thử tải [¹] | [`assets.rs`](xtask/src/assets.rs) |
| 🌙 **Âm lịch không dựa thư viện ngoài** | Tự viết từ công thức thiên văn của Jean Meeus: điểm sóc, tiết khí, tháng nhuận | So 1900–2100 với PyEphem: tháng âm lệch đúng một chỗ (7/1967) [²] | [`qplat-astro`](crates/qplat-astro/README.md) |
| 🔋 **Đẹp mà không hao pin** | Hiệu ứng chỉ chạy khi có việc; đứng yên thì không vẽ gì. Ngoại lệ: tuyết Noel (12–25/12) rơi nhẹ khi đang dùng trang, nghỉ sau 5 phút không thao tác | 0 khung hình trong 10 giây đứng yên [³] | [`gpu.spec.mjs`](tests/browser/specs/gpu.spec.mjs) |
| 🛡️ **Bảo mật chặt** | CSP `default-src 'none'`, Trusted Types, cấm `unsafe` trong Rust | Trình duyệt chặn script lạ chèn vào trang | [`security.rs`](crates/qplat-web/src/security.rs) |
| ⚖️ **Ngân sách là luật** | Dung lượng, tốc độ, RAM, số lớp kính mờ đều có ngưỡng; vượt là không merge | Ngưỡng hiện nội dung chính (LCP) trên điện thoại giả lập: dưới 1 giây | [`budgets.json`](tests/budgets.json) |

<sub>¹ Máy CI, ngày 30/12/2026, bản 1.9.0, đăng nhập tắt ([lượt chạy](https://github.com/mquan1192/qdash/actions/runs/52791149980)). ² [Ghi chú độ chính xác](crates/qplat-astro/README.md#accuracy-and-known-limits). ³ [Báo cáo GPU](docs/reports/R2-gpu.md), ngày 21/12/2026.</sub>

```mermaid
flowchart LR
    N["🌐 Nguồn ngoài<br/>thời tiết · giá · tin"] -->|tác vụ nền lấy định kỳ| H[("Hub<br/>giữ bản tốt gần nhất")]
    A["🏠 Ứng dụng QHome"] -->|kiểm sống| H
    H --> S["🦀 qdash<br/>dựng HTML"]
    S --> B["📱 Trình duyệt"]
```

## 🚦 Trạng thái

| Mục | Hiện tại (ngày 02/01/2027) |
|---|---|
| Giai đoạn | Đang chạy bản 1.10.0 (header chung các trang QHome) ở [qhome.cloud](https://qhome.cloud/), bản 1.11.0 (sửa các lỗi giao diện tìm được khi rà soát 1.10.0, bố trí lại các trang, phong cảnh mới) chờ cài, bản 1.12.0 (điện thoại, tin tức, tìm kiếm) đang làm |
| Đã có | Tổng quan, Lịch & Thời tiết, Thị trường, Tin tức, tìm kiếm, giao diện sáng / tối, Việt / Anh |
| Đã bật trên máy | Đăng nhập QHome và linh thú con giáp (từ 01/01/2027; mặc định trong mã là tắt) |
| Chưa có | Số đo tốc độ trên điện thoại thật |

Chi tiết và việc còn mở: [`docs/STATUS.md`](docs/STATUS.md).

## 📸 Ảnh

<img src="docs/anh/anh-sang.webp" alt="Trang tổng quan giao diện sáng trên máy bàn" />

*Tổng quan trên máy bàn, giao diện sáng.*

<img src="docs/anh/anh-toi.webp" alt="Trang tổng quan giao diện tối trên máy bàn" />

*Cùng trang đó, giao diện tối với cảnh đêm.*

<img src="docs/anh/anh-linh-thu.webp" width="480" alt="Thẻ Hôm nay của người đã đăng nhập, linh thú trâu ở góc phải đang chào" />

*Linh thú con giáp ở góc thẻ Hôm nay, chỉ người đã đăng nhập thấy (mặc định tắt).*

## 🚀 Chạy thử

Cần [rustup](https://rustup.rs/); phiên bản trình biên dịch đã ghim trong `rust-toolchain.toml`.

```sh
cargo xtask assets
mkdir -p /tmp/qdash-data
sed 's|^data_dir = .*|data_dir = "/tmp/qdash-data"|' config/example/qdash.toml > /tmp/qdash.toml
cargo run -p qdash -- serve --config /tmp/qdash.toml   # mở http://127.0.0.1:8080/ thấy trang là đạt
```

Bản tiếng Anh ở `/en/`. Đổi địa chỉ bằng `QDASH_LISTEN=127.0.0.1:9000`. Không có mạng thì các ứng dụng mẫu hiện "Ngừng".

## 🛠️ Vận hành

| Việc | Lệnh hoặc nơi xem |
|---|---|
| Cài / cập nhật | Giải nén vào thư mục phiên bản, trỏ symlink `current`, khởi động lại: [`docs/ops/HOST.md`](docs/ops/HOST.md) |
| Quay lại bản cũ | Trỏ `current` về thư mục bản trước rồi `systemctl restart qdash.service` |
| Kiểm file phát hành | [`release/README.md`](release/README.md) |
| Log | `journalctl -u qdash.service` |
| Kiểm sống | `/healthz` (phiên bản: `/version`) |
| Kiểm nguồn dữ liệu | `/api/sources`; hỏi thử từng nguồn: `qdash check-sources` |
| Cấu hình | `/etc/qdash/qdash.toml`; chạy `qdash check-config` trước mỗi lần đổi |
| Bật đăng nhập | `[account] enabled = true` và ba biến `QID_*`: [`docs/ops/HOST.md`](docs/ops/HOST.md#sign-in-190-off-by-default) |

## 📁 Cấu trúc

| Đường dẫn | Là gì |
|---|---|
| `crates/qdash*` | Ứng dụng: máy chủ, cấu hình, nguồn dữ liệu |
| `crates/qplat-*` | Phần dùng chung: thiên văn, nền web |
| `vendor/qid-client` | Thư viện đăng nhập QHome, chép từ repo `qid`, không sửa ở đây |
| `web/`, `locales/` | CSS, JavaScript, biểu tượng, chữ Việt và Anh |
| `xtask/` | Đóng gói file web và các bước kiểm |
| `tests/` | Kiểm trên trình duyệt và ngân sách |
| `release/` | Đóng gói, ký và phát hành |

## ✅ Kiểm trước khi merge

```sh
cargo xtask ci                   # fmt, clippy, test, deny, lint, phông (cần cargo-deny)
cargo xtask assets
cargo build --release --locked --target x86_64-unknown-linux-musl -p qdash
cargo xtask budget --require     # dung lượng
cargo xtask loadtest --require   # p95, RAM, tắt sạch
tests/browser/run.sh             # Playwright và axe
QDASH_VITALS=1 tests/browser/run.sh   # LCP, CLS, INP
```

Lần đầu chạy kiểm trình duyệt: `cd tests/browser && npm ci && npx playwright install chromium`.

## 📚 Tài liệu

| Bạn cần | Xem |
|---|---|
| Mục tiêu, kiến trúc, ngân sách | [`docs/brief/`](docs/brief/00-PROMPT.md) |
| Cài trên máy chủ | [`docs/ops/HOST.md`](docs/ops/HOST.md) |
| Giao diện đang dùng: màu, chữ, cỡ, chuyển động | [`docs/DESIGN.md`](docs/DESIGN.md) |
| Tiến độ | [`docs/STATUS.md`](docs/STATUS.md) |
| Quy tắc cho Claude | [`CLAUDE.md`](CLAUDE.md) |

## ⚠️ Giới hạn

- Số đo tốc độ lấy trên máy CI, không phải điện thoại thật.
- Thời tiết, giá, tin và biểu đồ phụ thuộc nguồn bên ngoài; nguồn lỗi thì dữ liệu cũ đi hoặc trống.
- Lịch âm tính trong khoảng 1900–2100, múi giờ UTC+7.

## 📄 Giấy phép

[Apache-2.0](LICENSE). Biểu tượng và phông chữ của bên thứ ba: [NOTICE](NOTICE).
