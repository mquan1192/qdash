# qdash UI strings, Vietnamese (the reference language): main.ftl.
# Shared strings: brand, page title and description, words every card uses.
# Owner: R1-01 (coordinator-owned). Terms follow docs/brief/08-GLOSSARY.md; every key
# also exists in locales/en/main.ftl.
# Rules: one message per piece of UI; Rust passes numbers and enum keys,
# wording and order live here. Variables named after a placeholder in braces
# ("{up}") also feed the script strings: the server formats them with the
# placeholder as the value.

-brand = QHome

site-title = { -brand }
site-description = { -brand }: trang chủ của cả nhà. Âm lịch, thời tiết, giá cả, ứng dụng và tin tức.

skip-link = Tới nội dung chính

soon = Sắp có

# $name: an app or link name from config.
about-button = Giới thiệu
    .aria-label = Giới thiệu { $name }
open-link = Mở { $name }
close = Đóng

# Vietnamese has one plural form.
apps-count = { $count } ứng dụng
amount-vnd = { NUMBER($amount, style: "currency", currency: "VND") }
