# qdash: rules for every agent

qdash is the new home page of QHome (`https://qhome.cloud/`): a single Rust binary that replaces a Next.js dashboard. Read first: [docs/STATUS.md](docs/STATUS.md) (what runs, what is open) and [docs/DESIGN.md](docs/DESIGN.md) (the look in force). When the task needs it: the brief's [01-VISION](docs/brief/01-VISION.md), [02-CONTRACT](docs/brief/02-CONTRACT.md) (what must keep working), [06-BUDGETS](docs/brief/06-BUDGETS.md), [08-GLOSSARY](docs/brief/08-GLOSSARY.md), [10-TEAM](docs/brief/10-TEAM.md), and [04-DESIGN-DIRECTIONS](docs/brief/04-DESIGN-DIRECTIONS.md) for why a choice was made. 00, 03, 05, 07 and 09 are history.

## Non-negotiable

1. **Clean room.** Never copy code, templates, CSS, Tailwind classes or React components from `gethomepage/homepage` (GPL-3.0) or any other GPL project. This repository is Apache-2.0. Write everything yourself. If you looked at GPL code for an idea, write the idea down in your own words first and implement from that note.
2. **No secrets, no private infrastructure.** This repository is public. Never commit tokens, keys, passwords, internal IP addresses, internal host names, reverse-proxy or hypervisor details. Operations knowledge lives in a private repository you cannot see; do not ask for it. Use only public URLs (`https://*.qhome.cloud/...`) and the sample config in `config/example/`.
3. **No deploy.** You never deploy, never touch the home network and never edit other repositories. Your output is merged code and, at the end, a signed release built by GitHub Actions.
4. **Run in one go.** Decide simple things yourself and record them ([10-TEAM](docs/brief/10-TEAM.md) § 7). Stop only for the few questions § 7 reserves for the owner, batched.
5. **Wow, but cheap.** Every visible change meets the quality bar in [01-VISION](docs/brief/01-VISION.md) and the budgets in [06-BUDGETS](docs/brief/06-BUDGETS.md). A budget failure blocks the merge.
6. **Two languages.** Vietnamese is the default and the reference; English is complete, never a fallback stub. See [05-ARCHITECTURE](docs/brief/05-ARCHITECTURE.md) § i18n and [08-GLOSSARY](docs/brief/08-GLOSSARY.md).

## Roles and models

Sessions have no fixed names. Each session reads `docs/STATUS.md` and takes the coordinator or worker role as described in [10-TEAM](docs/brief/10-TEAM.md) § 1, and chooses the model tier for each task by § 3 (owner, 30/12/2026: prefer Opus and Sonnet with a fitting effort, a little higher when unsure; Fable only for large investigations; Haiku for lookups).

Reviews run with a fresh context: the reviewer reads the PR, the brief, screenshots and measurements, never edits product code. Use the Q Kit plugins enabled in `.claude/settings.json` (`q-design:web` for design and audits, `q-design:liquid-glass` for glass, `q-code:change`, `q-review:code`, `q-write:edit`, `q-research` for research questions).

## Working rules

- One step = one PR from a branch (`d0/...`, `r0/...`, `r1/...`, `r2/...`, `fix/...`). Merge only when `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, the browser checks and the budget checks pass, and REVIEW has no open blocking finding.
- Every PR body ends with a short report **in Vietnamese** for the owner: what changed, measurements, screenshots (390 and 1440 px, light and dark), what was not checked.
- Label claims VERIFIED (you ran it), OBSERVED (you saw it), INFERRED, PROPOSED or UNKNOWN. Never claim a check you did not run.
- Smallest change that does the job; no unrelated refactors.
- Commit author email: `mquan1192@users.noreply.github.com`.
