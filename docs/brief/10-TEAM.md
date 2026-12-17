# 10. Team: models, sessions and who does what

The project starts with **one LEAD session on Claude Opus 5.5, effort high**. LEAD runs the project to v1.0.0: it plans, splits the work, picks the right model for each piece, opens helpers, merges, and reports to the owner at the gates. The owner authorises LEAD to use Claude Fable 5.2 (costlier) for the roles below, and Claude Sonnet 5.5 for routine work.

## Roles

| Role | Model and effort | Use for | How LEAD starts it |
|---|---|---|---|
| LEAD | Opus 5.5, high | Planning, task split, integration, merges, gate reports, final say on trade-offs | The owner opens it (00-PROMPT § 1) |
| ARCH | Fable 5.2, high | D0 research and architecture, hard design decisions, anything stuck after two attempts | Subagent with `model: fable` for a focused question; a separate cloud session (00-PROMPT § 2) for long research |
| REVIEW | Fable 5.2, high | Independent review at every gate and before each merge of R0–R2: correctness, security, budgets, polish score | Subagent with `model: fable`, fresh context, given only the PR, brief and evidence |
| BUILD | Opus 5.5, high (xhigh for the R0 architecture and the R2 effects pass) | Core Rust code, templates, data jobs, effects, glass, motion | LEAD itself, or a separate session (00-PROMPT § 3) when two streams can run in parallel |
| WORKER | Sonnet 5.5, medium or high | Mechanical work: locale files and glossary, test scaffolding, screenshot runs, budget scripts, docs, icon export, contract checklist | Subagent with `model: sonnet` |
| SCOUT | Haiku 5.5 (optional) | Wide read-only searches (docs, crates, licences) where only the conclusion matters | Subagent with `model: haiku` |

## How LEAD chooses

- Start every task on Opus 5.5 high (LEAD or BUILD).
- **Move up to Fable** when: the task is an architecture or design decision that is costly to reverse; a bug or design problem resists two attempts; the gate review is due; security is involved.
- **Move down to Sonnet** when: the task is fully specified and mechanical, its result is checked by a test or a script, and it touches files no one else is editing.
- **Raise effort to xhigh** (same model) before switching models when the problem is depth, not breadth.
- Record each choice in `docs/STATUS.md` (task, model, effort, why, result) so the owner can see where tokens go.

## Parallel work rules

- One writer per set of files. Before starting a helper, LEAD writes its scope (files it may touch, done-when) in `docs/STATUS.md`.
- Helpers work on their own branch and open a PR to `main`; LEAD integrates.
- REVIEW never edits product code; it writes `docs/reviews/<step>-<n>.md`.
- A separate cloud session is worth it only for work that runs hours on its own (long research, a second build stream). Short or dependent work stays in LEAD's session as subagents.
- Cloud sessions cannot start other cloud sessions by themselves: when LEAD wants one, it writes the ready-to-paste prompt (from 00-PROMPT § 2–3, filled in) into `docs/STATUS.md` and asks the owner in the PR report.

## STATUS.md

LEAD keeps `docs/STATUS.md` current: phase, tasks (owner, model, state), open questions for the owner, last gate result, next step. Any new session reads it first.
