# 10. Team: sessions, models and automatic model choice

The project runs inside a Claude cloud project. The platform may create sessions by itself and gives them no role names, so **no session can rely on being called "LEAD" or anything else**. Roles live in `docs/STATUS.md`, and every session decides what to do and which model to use from this file and from STATUS.

Owner, 30/12/2026: prefer Opus and Sonnet, at an effort that fits the task (a little higher when unsure); Fable only for tasks that need large reasoning and investigation. § 3 follows this; the older rule is in this file's Git history.

## 1. Every session, at start

1. Read `CLAUDE.md` and what it lists.
2. Note your own model and effort (from your system information). Write them in your first STATUS update.
3. Decide your role from STATUS:
   - **No STATUS.md, or the coordinator has not updated it for more than 2 hours** → you are the **coordinator**. Create or take over STATUS.md, write `Coordinator: <session date/time>, <model>`, and continue from the "Next" line.
   - **A coordinator is active** → you are a **worker**. Take the first task in the queue that is `ready`, matches your model (table in § 3) and touches no file another `in progress` task touches. Mark it `in progress: <you>`. If none fits, say so in STATUS and stop.
4. Before you stop, update STATUS: what you did, what is left, the next step, and anything the owner must decide.

## 2. Coordinator duties

- Keep `docs/STATUS.md` current (format in § 6): phase, task queue, who works on what, open questions, the next step.
- Split each phase in [09-PHASES](09-PHASES.md) into tasks small enough for one PR, each with a file scope, a done-when, and a **model tier** (§ 3).
- Do the work itself or hand pieces to **subagents with the right model** (`model: fable`, `model: sonnet`, `model: haiku` in the Agent tool). Subagents are the default way to use another model: they work inside your session, return a result, and need nothing from the owner.
- Integrate, run all checks, merge, and stop at owner gates with a Vietnamese report.

## 3. Choosing the model automatically

Pick the tier by the task, not by habit. Write the choice and the reason in STATUS before starting.

| Tier | Model and effort | Task types |
|---|---|---|
| **T1 Investigate** | Fable, high or xhigh | Only a large investigation or a large architecture question that Opus could not settle |
| **T2 Think and build** (default) | Opus, high (xhigh for a hard bug or a wide change) | Design, architecture, Rust and data work, glass and motion, hard debugging, security, every review |
| **T3 Routine** | Sonnet, medium or high | Usual code and interface changes with a clear result, locale files, tests from a written spec, docs, screenshot runs |
| **T4 Scout** | Haiku, low | Lookups and small repeated work: which file defines X, link checks |

### Rules

- **Start at T2 or T3.** Move up only for a reason you can write in one line.
- **Up to T1** when two honest attempts at T2, xhigh, failed, or the question needs a wide investigation.
- **Down to T3/T4** when all are true: the task is fully specified, a test or script checks the result, it touches no file under active design, and a mistake is cheap to fix.
- **Effort before model**: if the problem is depth (a hard bug, a subtle layout), raise effort to xhigh on the same model before switching to T1.
- **Never review your own work.** A review is T2 with a fresh context: give the reviewer only the PR, the brief, screenshots and measurements.
- **Translations**: T3 drafts, T2 checks Vietnamese tone and terms against 08-GLOSSARY.
- **If you are a worker on the wrong model** (e.g. you run on Sonnet and the only ready task is T1), do not do it. Either take another task that fits, or, if you can start subagents, run the task through a subagent of the right tier.
- **Budget awareness**: T1 costs much more than T2. Keep it rare, and note why in STATUS.

## 4. Parallel work

- One writer per set of files. Every task in STATUS lists its file scope; a second task touching the same files waits.
- Each task works on its own branch and opens a PR to `main`. The coordinator (or the worker, if the coordinator allows it in the task) merges after checks pass.
- Reviews never edit product code; they write `docs/reviews/<step>-<n>.md`.

## 5. When the owner opens or continues a session

Whatever the owner pastes (see [00-PROMPT](00-PROMPT.md)), the session follows § 1. A message from the owner always wins over STATUS: if it changes the plan, update STATUS first.

## 7. Autonomy: decide simple things yourself, run in one go

The owner wants the project to run without stopping for small questions. Decide, record, continue.

**Decide yourself** (write one line in STATUS § Decisions: what, why, how to undo):
- Libraries and crates under permissive licences (MIT, Apache-2.0, BSD, ISC, Zlib, MPL-2.0, OFL for fonts); their patch and minor updates.
- Names, file layout, module boundaries, test strategy, CI details.
- Visual details inside the chosen direction: spacing, radii, shadows, timing curves, icon tweaks, micro-interactions, copy wording that follows 08-GLOSSARY.
- Fixing review findings, splitting or reordering tasks, model tiers (§ 3), retrying flaky CI once, merging PRs whose checks are green.
- Clarifying the brief when it is ambiguous, without changing scope (mark the edit "clarification").

**Ask the owner** (only these; batch them, never one at a time):
- The design direction (D0 gate) and v1.0.0 (R2 gate).
- Removing or changing an item of 02-CONTRACT; raising a budget in 06-BUDGETS.
- A GPL/AGPL/LGPL dependency, a paid service, a new external account or secret.
- Weakening security (CSP exceptions beyond the brief, new third-party scripts).
- Anything outside this repository (other repos, servers, DNS, deploy).

**When unsure:** take the option that is easier to undo, write it in STATUS as `Assumption: ...`, and keep going. Put non-blocking questions in "Owner decisions needed"; stop only if every remaining task depends on the answer.

**Repository automation (set up in R0):**
- `.github/workflows/ci.yml` on every PR and push to `main`: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, budget checks, Playwright + axe. The repository is public, so Actions are free.
- Merge with `gh pr merge --auto --squash` (auto-merge is enabled): the PR merges itself when checks pass; head branches are deleted after merge.
- Once CI is green on `main`, ask the owner (in the R0 report) to turn on a ruleset for `main` requiring the CI checks, if the session cannot do it itself.
- `.github/workflows/advisories.yml` every day: `cargo deny check advisories` on `main` (since 03/01/2027).
- Dependabot (or Renovate) for Cargo and Actions, weekly; patch and minor updates auto-merge when CI passes.

## 6. STATUS.md format

```markdown
# qdash status
Updated: <YYYY-MM-DD HH:MM> by <model, role>
Coordinator: <session start time, model> (last update <time>)
Phase: <D0-A | D0-B | R0 | R1 | R2 | v1.0.0>
Next: <one line>

## Owner decisions needed
- <question, options, recommendation> (or "none")

## Tasks
| ID | Task | Tier | Model used | Files | State | PR |
|---|---|---|---|---|---|---|
| T-001 | Answer RQ-01 | T1 | Fable 5.2 high | docs/research/RQ-01.md | done | #3 |

## Decisions and assumptions
| Date | Decision / Assumption | Why | How to undo |
|---|---|---|---|

## Model log
| Date | Task | Tier chosen | Why |
|---|---|---|---|

## Gate results
- D0: <date, polish scores, owner choice>
```
