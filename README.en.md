[Tiếng Việt](README.md) · English

<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&color=0:064e3b,55:0f766e,100:c9a227&height=190&section=header&text=qdash&fontSize=56&fontColor=ffffff&fontAlignY=36&desc=The%20QHome%20home%20page%20%C2%B7%20light%20and%20still%20pretty&descSize=18&descAlignY=58" width="100%" alt="qdash · the QHome home page, light and still pretty" />

**qdash** is the QHome home page: time, lunar date, weather, prices, news and every app of the household in one place. Written in Rust, shipped as one binary, in Vietnamese and English.

[![Open](https://img.shields.io/badge/Open-qhome.cloud-0f766e?style=for-the-badge)](https://qhome.cloud/)
[![Rust](https://img.shields.io/badge/Rust-axum-8a1c12?style=for-the-badge&logo=rust&logoColor=white)](#-technical-highlights)
[![Release](https://img.shields.io/github/v/release/mquan1192/qdash?style=for-the-badge&label=release&color=0f766e)](https://github.com/mquan1192/qdash/releases)
[![Licence](https://img.shields.io/badge/licence-Apache_2.0-555?style=for-the-badge)](LICENSE)

<img src="docs/anh/demo.webp" width="270" alt="Animation: opening the page on a phone on Tết and scrolling down" />
<img src="docs/anh/demo-toi.webp" width="270" alt="Animation: searching Tết without accents, then switching to the dark theme" />

<sub>The real page in a phone viewport, sample data, clock set to Lunar New Year's Day 2027.</sub>

</div>

## ✨ What it does

| | |
|---|---|
| 🚪 **One front door** | Every QHome app and utility on one page, each with a live up or down status. |
| 📅 **Vietnamese calendar** | Lunar date, can chi, solar terms, holidays, auspicious hours; open any day to see how good it is. |
| 📈 **At a glance** | Weather, exchange rates, gold and fuel prices, domestic and world news. |
| 🫧 **Liquid glass** | The header, floating panels and the lens over an app are real glass whose edges bend the picture in Chrome and Edge; a slow machine falls back to painted glass. |
| 🔠 **Easy to read** | On a desktop every group has its own card, gathered in the middle with room for the scene; a "Big text" (`A+`) button, on phones too, enlarges text and icons. That choice and the theme are shared with the other QHome sites. |
| 🐐 **With some life** | Holiday decorations. At the foot of the page, Vietnam by day, from the terraced fields of the north-west to Sài Gòn, and by night a house among fields and gardens. Visitors signed in to QHome get their own zodiac pet (since 1.9.0, off by default). |

## 🧠 Technical highlights

| Problem | Approach | Measured | Source |
|---|---|---|---|
| 🚀 **Visible at once** | Server-rendered HTML; background tasks fetch data, so no visitor waits for a third party | First load: JS 8.5 KB, CSS 33 KB, font 26.6 KB (gzip). Page response p95 0.4 ms [¹] | [`hub.rs`](crates/qdash-data/src/hub.rs) |
| 🦀 **Small footprint** | One binary with all web files built in | 13.3 MB binary; about 12 MB RAM, 17.5 MB peak under load [¹] | [`assets.rs`](xtask/src/assets.rs) |
| 🌙 **Lunar calendar with no library** | Written from Jean Meeus's astronomical formulas: new moons, solar terms, leap months | Against PyEphem over 1900–2100: lunar months differ in exactly one place (7/1967) [²] | [`qplat-astro`](crates/qplat-astro/README.md) |
| 🔋 **Effects that cost nothing at rest** | Animation runs only when something happens. Exception: the Christmas snow (12–25/12) falls while the page is in use and stops after 5 idle minutes | 0 frames drawn in 10 idle seconds [³] | [`gpu.spec.mjs`](tests/browser/specs/gpu.spec.mjs) |
| 🛡️ **Strict security** | CSP `default-src 'none'`, Trusted Types, `unsafe` forbidden in Rust | The browser blocks injected scripts | [`security.rs`](crates/qplat-web/src/security.rs) |
| ⚖️ **Budgets are merge gates** | Size, speed, RAM and glass layers have limits; over the limit does not merge | Largest contentful paint limit on a simulated phone: under 1 second | [`budgets.json`](tests/budgets.json) |

<sub>¹ CI machine, 30/12/2026, version 1.9.0, sign-in off ([run](https://github.com/mquan1192/qdash/actions/runs/52791149980)). ² [Accuracy notes](crates/qplat-astro/README.md#accuracy-and-known-limits). ³ [GPU report](docs/reports/R2-gpu.md), 21/12/2026.</sub>

```mermaid
flowchart LR
    N["🌐 External sources<br/>weather · prices · news"] -->|fetched on a schedule| H[("Hub<br/>keeps the last good copy")]
    A["🏠 QHome apps"] -->|health check| H
    H --> S["🦀 qdash<br/>renders HTML"]
    S --> B["📱 Browser"]
```

## 🚦 Status

| | As of 02/01/2027 |
|---|---|
| Stage | 1.10.0 (the header shared by the QHome sites) is running at [qhome.cloud](https://qhome.cloud/); 1.11.0 (the interface defects found in a review of 1.10.0, a new layout of the pages, a new scene) waits for its install, 1.12.0 (phone, news, search) is in progress |
| Done | Overview, Calendar & Weather, Markets, News, search, light / dark themes, Vietnamese / English |
| Switched on at qhome.cloud | QHome sign-in and the zodiac pet (since 01/01/2027; off by default in the code) |
| Missing | Speed measurements on a real phone |

Details and open work: [`docs/STATUS.md`](docs/STATUS.md).

## 📸 Screenshots

<img src="docs/anh/anh-sang.webp" alt="Overview on a desktop, light theme" />

*Overview on a desktop, light theme.*

<img src="docs/anh/anh-toi.webp" alt="Overview on a desktop, dark theme" />

*The same page, dark theme with the night scene.*

<img src="docs/anh/anh-linh-thu.webp" width="480" alt="The Today card of a signed-in visitor, a buffalo pet saying hello in its corner" />

*The zodiac pet in the corner of the Today card, for signed-in visitors only (off by default).*

## 🚀 Try it

You need [rustup](https://rustup.rs/); `rust-toolchain.toml` pins the compiler.

```sh
cargo xtask assets
mkdir -p /tmp/qdash-data
sed 's|^data_dir = .*|data_dir = "/tmp/qdash-data"|' config/example/qdash.toml > /tmp/qdash.toml
cargo run -p qdash -- serve --config /tmp/qdash.toml   # it works if http://127.0.0.1:8080/ shows the page
```

English is at `/en/`. `QDASH_LISTEN=127.0.0.1:9000` changes the address. Without network access the sample apps read "Down".

## 🛠️ Operations

| Task | Command or place |
|---|---|
| Install / update | Unpack into a release folder, point the `current` symlink at it, restart: [`docs/ops/HOST.md`](docs/ops/HOST.md) |
| Roll back | Point `current` at the previous folder, then `systemctl restart qdash.service` |
| Verify a release file | [`release/README.md`](release/README.md) |
| Logs | `journalctl -u qdash.service` |
| Health | `/healthz` (version: `/version`) |
| Data sources | `/api/sources`; ask each one once: `qdash check-sources` |
| Configuration | `/etc/qdash/qdash.toml`; run `qdash check-config` before every change |
| Switch sign-in on | `[account] enabled = true` and three `QID_*` variables: [`docs/ops/HOST.md`](docs/ops/HOST.md#sign-in-190-off-by-default) |

## 📁 Layout

| Path | What |
|---|---|
| `crates/qdash*` | The app: server, configuration, data sources |
| `crates/qplat-*` | Shared parts: astronomy, web base |
| `vendor/qid-client` | The QHome sign-in library, copied from the `qid` repository, never edited here |
| `web/`, `locales/` | CSS, JavaScript, icons, Vietnamese and English text |
| `xtask/` | Asset packaging and checks |
| `tests/` | Browser tests and budgets |
| `release/` | Packaging, signing and publishing |

## ✅ Checks before merge

```sh
cargo xtask ci                   # fmt, clippy, test, deny, lint, fonts (needs cargo-deny)
cargo xtask assets
cargo build --release --locked --target x86_64-unknown-linux-musl -p qdash
cargo xtask budget --require     # sizes
cargo xtask loadtest --require   # p95, RAM, clean shutdown
tests/browser/run.sh             # Playwright and axe
QDASH_VITALS=1 tests/browser/run.sh   # LCP, CLS, INP
```

Before the first browser run: `cd tests/browser && npm ci && npx playwright install chromium`.

## 📚 Documentation

| You need | See |
|---|---|
| Goals, architecture, budgets | [`docs/brief/`](docs/brief/00-PROMPT.md) |
| Installing on a server | [`docs/ops/HOST.md`](docs/ops/HOST.md) |
| The look in force: colours, type, sizes, motion | [`docs/DESIGN.md`](docs/DESIGN.md) |
| Progress | [`docs/STATUS.md`](docs/STATUS.md) |
| Rules for Claude | [`CLAUDE.md`](CLAUDE.md) |

## ⚠️ Limits

- Speed figures come from a CI machine, not a real phone.
- Weather, prices, news and charts depend on external sources; if one fails, its data goes stale or blank.
- The lunar calendar covers 1900–2100 at UTC+7.

## 📄 Licence

[Apache-2.0](LICENSE). Third-party icons and font: [NOTICE](NOTICE).
