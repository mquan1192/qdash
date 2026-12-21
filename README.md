# qdash

**Tiếng Việt** · [English](#english)

Trang chủ mới của QHome, viết bằng Rust: một file chạy, nhẹ, nhanh, có hiệu ứng đẹp mà không tốn tài nguyên. Hai ngôn ngữ: tiếng Việt (chính) và tiếng Anh.

Giai đoạn R0 đã xong: máy chủ chạy được (`qdash serve`), có thẻ Hôm nay, Cửa chính với trạng thái ứng dụng trực tiếp, giao diện sáng / tối và kiểm tra cấu hình (`qdash check-config`). Các phần Thị trường, Lịch và Tin tức đến ở R1. Cách chạy thử và các bước kiểm tra ở phần tiếng Anh bên dưới; cách đặt trên máy chủ web ở [docs/ops/HOST.md](docs/ops/HOST.md) (tiếng Anh). Đọc [docs/brief/](docs/brief/00-PROMPT.md) để biết mục tiêu, kiến trúc và các bước.

Giấy phép: [Apache-2.0](LICENSE). Bên thứ ba (biểu tượng, phông chữ): [NOTICE](NOTICE).

---

## English

The new home page of QHome, written in Rust: one binary, light and fast, with rich but cheap effects. Two languages: Vietnamese (default) and English.

Phase R0 is done: the server runs (`qdash serve`) with the Today card, the front door with live app status, light and dark themes, and config checking (`qdash check-config`). Markets, Calendar and News come in R1. See [docs/brief/](docs/brief/00-PROMPT.md) for the goals, architecture and phases.

### Build and run locally

You need [rustup](https://rustup.rs/); `rust-toolchain.toml` pins the compiler (1.100.1, with rustfmt and clippy) and rustup installs it on first use.

```sh
cargo xtask assets               # hash and compress web/ into dist/ (embedded in the binary)
cargo build -p qdash             # without dist/, a debug build serves web/ from disk instead
cargo run -p qdash -- --version  # prints "qdash <version>"
cargo run -p qdash -- check-config config/example/qdash.toml

# Serve the page with the example config on http://127.0.0.1:8080/ (/en/ for English).
# The example writes to /var/lib/qdash; point data_dir at a folder you own:
mkdir -p /tmp/qdash-data
sed 's|^data_dir = .*|data_dir = "/tmp/qdash-data"|' config/example/qdash.toml > /tmp/qdash.toml
cargo run -p qdash -- serve --config /tmp/qdash.toml
```

`QDASH_LISTEN=127.0.0.1:9000` changes the address. The example's apps point at public `https://*.qhome.cloud` URLs; without network access they read "Ngừng" / "Down".

### On the web host

Releases are installed under `/opt/dashboard/releases/<tag>` with a `current` symlink, configured from `/etc/qdash/qdash.toml` and the host's site list and addresses: [docs/ops/HOST.md](docs/ops/HOST.md) (layout, `qdash.service` example, site contract check).

### Checks

Every pull request must pass these (`.github/workflows/ci.yml`):

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny --locked check        # needs cargo-deny: cargo install cargo-deny --locked
cargo xtask lint                 # templates, registry, imports, Trusted Types
cargo xtask fonts --check        # pinned font file, OFL text, tabular digits
cargo xtask ci                   # all of the above, in order
```

Budgets (`tests/budgets.json`, 06-BUDGETS) on a release build:

```sh
cargo xtask assets
cargo build --release --locked --target x86_64-unknown-linux-musl -p qdash
cargo xtask budget --require     # JS (first load, total), CSS, font, HTML, binary
cargo xtask loadtest --require   # p95 latency, RSS, clean shutdown
```

Browser tests (Playwright with axe, Chromium, 390 and 1440 px, both languages and themes):

```sh
cd tests/browser && npm ci && npx playwright install chromium && cd ../..   # once
tests/browser/run.sh                     # functional specs (builds the test-hook binary)
QDASH_VITALS=1 tests/browser/run.sh      # then LCP, CLS and INP on the release build
```

Licence: [Apache-2.0](LICENSE). Third-party material (icons, font): [NOTICE](NOTICE).
