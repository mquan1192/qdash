# 10. Team: sessions, models and automatic model choice

The project runs inside a Claude cloud project. The platform may create sessions by itself and gives them no role names, so **no session can rely on being called "LEAD" or anything else**. Roles live in `docs/STATUS.md`, and every session decides what to do and which model to use from this file and from STATUS.

The owner authorises the use of Claude Fable 5.2 (costlier) and Claude Sonnet 5.5 / Haiku 5.5 (cheaper) as described here. Default: Claude Opus 5.5, effort high.

## 1. Every session, at start

1. Read `CLAUDE.md`, this brief (01 → 10), then `docs/STATUS.md`.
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
| **T1 Think** | Fable 5.2, high | Architecture and research questions (07-RESEARCH); choices that are costly to reverse (config format, crate layout, data model, release pipeline); security review; every gate review and polish score; a problem that failed twice at T2 |
| **T2 Build** (default) | Opus 5.5, high | Rust code, templates, data jobs, CSS and JS, glass and motion, integration, fixing review findings, the coordinator's own work |
| **T2+ Deep build** | Opus 5.5, xhigh | The R0 skeleton and its architecture-in-code; the R2 effects pass (sky, entrance, glass, micro-interactions); performance tuning against the budgets; tricky bugs before escalating to T1 |
| **T3 Routine** | Sonnet 5.5, medium (high if it touches code) | Fully specified, checkable work: locale files and glossary entries, translations then checked by T1, tests from a written spec, screenshot and GIF runs, budget and lint scripts, icon export, docs and reports, the contract checklist, renames |
| **T4 Scout** | Haiku 5.5, low | Read-only searches where only the answer matters: crate versions and licences, which file defines X, link checks |

### Rules

- **Start at T2.** Move up or down only for a reason you can write in one line.
- **Up to T1** when: the decision is hard to undo; two honest attempts failed; the work is a review, a security question or a polish score; or the brief is ambiguous and a wrong guess is expensive.
- **Down to T3/T4** when all are true: the task is fully specified, a test or script checks the result, it touches no file under active design, and a mistake is cheap to fix.
- **Effort before model**: if the problem is depth (a hard bug, a subtle layout), raise effort to xhigh on the same model before switching to T1.
- **Never review your own work at the same tier.** Gate reviews are T1 with a fresh context: give the reviewer only the PR, the brief, screenshots and measurements.
- **Translations**: T3 drafts, T1 checks Vietnamese tone and terms against 08-GLOSSARY.
- **If you are a worker on the wrong model** (e.g. you run on Sonnet and the only ready task is T1), do not do it. Either take another task that fits, or, if you can start subagents, run the task through a subagent of the right tier.
- **Budget awareness**: T1 costs about twice T2. Keep T1 for thinking and judging, not for typing code. If a phase uses T1 for more than a third of its tasks, note why in STATUS.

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
