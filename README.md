# qdash

**Tiếng Việt** · [English](#english)

Trang chủ mới của QHome, viết bằng Rust: một file chạy, nhẹ, nhanh, có hiệu ứng đẹp mà không tốn tài nguyên. Hai ngôn ngữ: tiếng Việt (chính) và tiếng Anh.

Dự án đang ở giai đoạn chuẩn bị. Đọc [docs/brief/](docs/brief/00-PROMPT.md) để biết mục tiêu, kiến trúc và các bước.

Giấy phép: [Apache-2.0](LICENSE).

---

## English

The new home page of QHome, written in Rust: one binary, light and fast, with rich but cheap effects. Two languages: Vietnamese (default) and English.

The project is being prepared. See [docs/brief/](docs/brief/00-PROMPT.md) for the goals, architecture and phases.

### Build

You need [rustup](https://rustup.rs/); `rust-toolchain.toml` pins the compiler (1.100.1, with rustfmt and clippy) and rustup installs it on first use.

```sh
cargo build                      # debug build of the whole workspace
cargo run -p qdash -- --version  # prints "qdash <version>"
cargo xtask ci                   # the CI checks: fmt, clippy, test, cargo deny
```

`cargo xtask ci` needs `cargo-deny` (`cargo install cargo-deny --locked`). The workspace is a skeleton: `qdash serve` and `qdash check-config <path>` answer "not implemented yet" until the R0 tasks fill them (see `docs/research/ARCHITECTURE-D0.md` § 12).

Licence: [Apache-2.0](LICENSE).
