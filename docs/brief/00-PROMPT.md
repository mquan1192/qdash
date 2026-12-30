# 00. Prompts to run the project

> History (marked 30/12/2026), not required reading: the prompts that ran the project to v1.0.0. Work now starts from the owner's message, `CLAUDE.md` and [STATUS](../STATUS.md).

The project runs in a Claude cloud project on the repository `mquan1192/qdash`. Sessions may be created by the platform and have no role names; roles and model choice come from [10-TEAM](10-TEAM.md) and `docs/STATUS.md`. Start the project on **Claude Opus 5.5, effort high**.

## 1. Start (paste once, at the beginning)

```text
Project qdash, repository mquan1192/qdash.

Read CLAUDE.md, then docs/brief/01 → 10, then docs/STATUS.md if it exists. Follow docs/brief/10-TEAM.md § 1 to decide your role (coordinator or worker) and § 3 to choose the model tier for every task. You may use Claude Fable 5.2 (T1), Opus 5.5 (T2, default), Sonnet 5.5 (T3) and Haiku 5.5 (T4) through subagents with the matching model; record every choice and its reason in docs/STATUS.md.

Goal: run the project to v1.0.0 following docs/brief/09-PHASES.md. Between owner gates, keep going without asking. Stop only at an owner gate, when a rule in CLAUDE.md would be broken, or when a decision in "Owner decisions needed" blocks all remaining work.

If this is the first session: create docs/STATUS.md, then
1. D0-A: research questions marked D0 and docs/research/ARCHITECTURE-D0.md (T1);
2. D0-B: complete docs/brief/02-CONTRACT.md from the public site https://qhome.cloud/, then mockups H1, H2, H3 with motion clips and contrast receipts (T2, with T3 for screenshots and checklists), polish scores by a fresh T1 review;
3. stop at the D0 gate with a Vietnamese report: the three directions, scores, your recommendation.

Write every report to the owner in Vietnamese; code, comments and brief files in English.
```

## 2. Continue (a new session, or after the platform paused)

```text
Tiếp tục dự án qdash (mquan1192/qdash). Đọc CLAUDE.md, docs/brief/01 → 10, docs/STATUS.md; làm theo docs/brief/10-TEAM.md § 1 để nhận vai và § 3 để chọn model; làm tiếp từ dòng "Next" trong STATUS. Báo anh bằng tiếng Việt khi tới cổng duyệt.
```

## 3. Owner answers and requests

| Situation | Prompt |
|---|---|
| Choose a direction at D0 | `Anh chọn hướng H1 (hoặc: H1 nhưng lấy phần số liệu của H2). Ghi vào docs/STATUS.md rồi chạy tiếp R0 → R2 theo 09-PHASES.` |
| Status | `Báo tình hình ngắn bằng tiếng Việt từ docs/STATUS.md: bước hiện tại, việc đang chạy và model của từng việc, tỉ lệ việc dùng Fable, việc cần anh quyết.` |
| Change the look | `Anh muốn đổi: <mô tả>. Cập nhật brief nếu cần, làm trong PR riêng, chụp ảnh trước/sau.` |
| Too expensive | `Giảm chi phí: Fable chỉ dùng cho câu hỏi kiến trúc và review ở cổng; việc cơ học chuyển hết sang Sonnet; ghi thay đổi vào STATUS.` |
| Quality not good enough | `Chưa đủ "wow": cho review T1 mới chấm lại theo 01-VISION § Quality bar, liệt kê 10 chi tiết cần nâng, làm tiếp tới khi điểm ≥ 8.` |
| Approve v1.0.0 after the R2 demo | `Anh duyệt v1.0.0. Gắn tag v1.0.0 trên main, kiểm workflow release chạy xong (file, sha256, chữ ký), báo lại.` |

## Rules every session keeps

- Public repository: no secrets, no internal addresses.
- Clean room: no code from gethomepage/homepage or any GPL project.
- No deploy; the release is built by GitHub Actions from a tag.
