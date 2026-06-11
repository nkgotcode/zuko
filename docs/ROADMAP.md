# Zuko — Implementation Roadmap

> 3 phases. Phase 1 is shipped. Phases 2–3 are the path forward.

---

## Phase 1: Core Terminal Experience ✅ COMPLETE

**Goal:** A working terminal-first DSA browser with offline sync.

### What was built

```
zuko init    → Interactive config wizard (name, language, editor, difficulty, git)
zuko list    → Full-screen ratatui TUI with:
                 • Fuzzy search (nucleo-matcher)
                 • Topic filter popup (Ctrl+T)
                 • Difficulty filter popup (Ctrl+D)
                 • HTML→styled terminal question preview
                 • Keyboard-driven navigation
zuko sync    → Turso remote replica sync to local libsql DB
```

### Delivered artifacts

| Component | File(s) | Status |
|---|---|---|
| CLI framework (clap) | `main.rs` | ✅ |
| Config system (TOML) | `config/zuko_context.rs` | ✅ |
| Question data model | `types.rs` | ✅ |
| Remote DB sync (libsql/Turso) | `db/mod.rs`, `config/db.rs` | ✅ |
| Query layer (parameterized) | `db/zuko_cli.rs` | ✅ |
| TUI list + preview + popups | `ui/list.rs`, `ui/mod.rs` | ✅ |
| Fuzzy matcher | `utils/fuzzy_matcher.rs` | ✅ |
| HTML parser for TUI | `utils/parse_html.rs` | ✅ |
| UI theme constants | `config/ui.rs` | ✅ |
| Template scaffolding (drafted) | `templates/*.tera` | 🔧 Commented out |

### Known debt from Phase 1

| Issue | Severity | Action |
|---|---|---|
| Hardcoded Turso token in `config/db.rs` | **CRITICAL** | Move to env var / encrypted config in Phase 2 |
| `db/list.rs` has SQL injection via string format | HIGH | Replace with `zuko_cli.rs` parameterized queries (already exists) |
| `solve` command fully commented out | MEDIUM | Activate in Phase 2 |
| `zuko_user.rs` DB connection commented out | MEDIUM | Implement in Phase 2 |
| No error recovery in TUI (panics on DB failure) | MEDIUM | Add graceful error handling |
| `bootstrap_solution.rs` commented out | LOW | Uncomment + integrate in Phase 2 |

---

## Phase 2: Solve Loop & Progress Tracking 🔜 NEXT

**Goal:** Close the practice loop — pick a problem, scaffold it, solve it, track progress, build streaks.

**Estimated scope:** ~15 work items across 4 milestones.

---

### Milestone 2.1 — Solve Command & Scaffolding ✅ COMPLETE

> Unblock the core "practice" action.

| # | Task | Files | Depends on |
|---|---|---|---|
| 2.1.1 | Move DB secrets to env vars (`ZUKO_DB_URL`, `ZUKO_DB_TOKEN`) with fallback to config | `config/db.rs`, `main.rs` | ✅ |
| 2.1.2 | Uncomment + activate `bootstrap_solution.rs` | `utils/bootstrap_solution.rs` | ✅ |
| 2.1.3 | Wire `zuko solve <slug>` command end-to-end | `commands/solve.rs`, `main.rs` | ✅ |
| 2.1.4 | Add Enter key in TUI to trigger solve for selected question | `ui/list.rs` | ✅ |
| 2.1.5 | Git auto-init per problem directory (if `init_git` is true) | `utils/bootstrap_solution.rs` | — |

**Deliverable:** `zuko list` → select question → Enter → scaffolded directory opens in editor. (Note: Editor opening is manual or via config `editor_cmd`).

---

### Milestone 2.2 — User Database (Config + Progress)

> Single project-local SQLite for all user data — VCS-trackable.

The `user.db` lives at `<project_root>/.zuko/user.db`. It holds user config/preferences (replacing the TOML config for runtime data) and all progress data. Since it's a lightweight SQLite file in the project directory, it can optionally be committed to git.

| # | Task | Files | Depends on |
|---|---|---|---|
| 2.2.1 | Create `user.db` schema: `user_config`, `solves`, `skips` tables | `db/zuko_user.rs` | — |
| 2.2.2 | Auto-create `user.db` at `<project_root>/.zuko/user.db` on `zuko init` | `commands/init.rs`, `db/mod.rs` | 2.2.1 |
| 2.2.3 | Migrate user preferences from TOML to `user_config` table (username, editor, languages, difficulty) | `db/zuko_user.rs`, `config/zuko_context.rs` | 2.2.2 |
| 2.2.4 | Record solve event when user marks problem complete | `db/zuko_user.rs` | 2.2.1 |
| 2.2.5 | Streak calculation: current streak, longest streak, total solved | `db/zuko_user.rs` | 2.2.4 |
| 2.2.6 | Solve status in question list (✓ indicator) | `ui/list.rs`, `types.rs` | 2.2.4 |

**Deliverable:** Solved questions show a checkmark. All user data in one VCS-trackable file.

**Schema:**

```sql
-- <project_root>/.zuko/user.db

CREATE TABLE user_config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
-- Stores: username, editor_cmd, preferred_languages, difficulty,
--         init_git, track_progress, project_name

CREATE TABLE solves (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    question_slug TEXT NOT NULL,
    topic_slug TEXT NOT NULL,
    difficulty TEXT NOT NULL,
    language TEXT NOT NULL,
    solved_at TEXT NOT NULL,
    time_spent_s INTEGER,
    attempts INTEGER DEFAULT 1
);

CREATE TABLE skips (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    question_slug TEXT NOT NULL,
    skipped_at TEXT NOT NULL
);

CREATE INDEX idx_solves_topic ON solves(topic_slug);
CREATE INDEX idx_solves_date ON solves(solved_at);
CREATE INDEX idx_solves_slug ON solves(question_slug);
```

---

### Milestone 2.3 — Pick, Daily & Random

> Make question selection effortless and habit-forming.

| # | Task | Files | Depends on |
|---|---|---|---|
| 2.3.1 | `zuko pick [--topic] [--difficulty]` — random from filtered unsolved | `commands/pick.rs`, `main.rs` | 2.2.4 |
| 2.3.2 | `zuko daily` — deterministic daily question (date + username hash) | `commands/daily.rs`, `main.rs` | 2.2.4 |
| 2.3.3 | `zuko random` — true random from entire unsolved pool | `commands/random.rs`, `main.rs` | 2.2.4 |
| 2.3.4 | Daily question indicator in TUI footer ("Today: Two Sum") | `ui/list.rs` | 2.3.2 |

**Deliverable:** Three ways to get a question — curated daily, filtered random, pure random.

---

### Milestone 2.4 — Status & Config

> Visibility into progress. Easy config management.

| # | Task | Files | Depends on |
|---|---|---|---|
| 2.4.1 | `zuko status` — terminal dashboard (streak, total, by topic, by difficulty) | `commands/status.rs`, `main.rs` | 2.2.5 |
| 2.4.2 | `zuko config get <key>` / `zuko config set <key> <value>` (reads/writes `user.db` `user_config` table) | `commands/config.rs`, `main.rs` | 2.2.3 |
| 2.4.3 | Git auto-commit on solve confirmation (commit msg: "solve: two-sum [Easy]") | `utils/git.rs` | 2.1.5, 2.2.4 |

**Deliverable:** `zuko status` shows a Bloomberg-style stats panel. Git history = streak proof.

---

### Phase 2 — Exit Criteria

- [ ] `zuko solve` scaffolds problem directory and opens editor
- [ ] `zuko daily` returns the same question all day, different tomorrow
- [ ] `zuko status` displays current streak, longest streak, solve counts
- [ ] `user.db` stores config, preferences, solves, and streaks in project dir
- [ ] `user.db` is optionally committable to git
- [ ] Solved questions show ✓ in the list TUI
- [ ] Git commits are created automatically on solve
- [ ] No hardcoded secrets in source code
- [ ] All DB queries use parameterized bindings
- [ ] `db/list.rs` dead code removed or replaced

---

## Phase 3: Recommendation Engine & Community Contributions

**Goal:** Make Zuko intelligent about what to practice next, and let the community contribute questions to the core problem set.

**Estimated scope:** ~12 work items across 3 milestones.

---

### Milestone 3.1 — Recommendation Engine

> Lightweight, local-only, transparent question ranking.

| # | Task | Files | Depends on |
|---|---|---|---|
| 3.1.1 | Implement recommendation scorer module | `engine/recommend.rs` (new) | Phase 2 |
| 3.1.2 | `topic_gap` signal: prioritize under-practiced topics | `engine/signals/topic_gap.rs` | 3.1.1 |
| 3.1.3 | `difficulty_progression` signal: nudge toward next difficulty tier | `engine/signals/difficulty.rs` | 3.1.1 |
| 3.1.4 | `similar_momentum` signal: boost similar/next-challenge questions | `engine/signals/momentum.rs` | 3.1.1 |
| 3.1.5 | `freshness` signal: prefer never-attempted, decay skipped | `engine/signals/freshness.rs` | 3.1.1 |
| 3.1.6 | `streak_bonus` signal: increase difficulty during streaks | `engine/signals/streak.rs` | 3.1.1 |
| 3.1.7 | `zuko recommend` — surface top-1 recommendation with reason | `commands/recommend.rs` | 3.1.1 |
| 3.1.8 | Integrate recommendation into `zuko daily` (top-20 pool) | `commands/daily.rs` | 3.1.1 |

**Algorithm:**

```
score(q) = 0.35 × topic_gap(q)
         + 0.25 × difficulty_progression(q)
         + 0.15 × similar_momentum(q)
         + 0.15 × freshness(q)
         + 0.10 × streak_bonus(q)
```

All signals produce a normalized `0.0..1.0` score. Computed in-memory from `user.db` aggregates. Target: **< 1ms** for full ranking of 2000 questions.

**Deliverable:** `zuko recommend` explains why a question was chosen. `zuko daily` uses recommendation-aware selection.

---

### Milestone 3.2 — Community Question Contributions

> Let anyone contribute questions to the Zuko core DB via PR.

Community members contribute questions to the Zuko project (not separate packs). Questions are reviewed by maintainers, merged into the Turso remote DB, and CLI users pull them via `zuko sync`.

| # | Task | Files | Depends on |
|---|---|---|---|
| 3.2.1 | Define question TOML submission schema + validation | `contribute/schema.rs` (new) | — |
| 3.2.2 | `zuko contribute` — interactive wizard to scaffold a question TOML for PR submission | `commands/contribute.rs` | 3.2.1 |
| 3.2.3 | Validation: reject malformed/duplicate questions before PR | `contribute/schema.rs` | 3.2.1 |
| 3.2.4 | Remote version check: compare local replica version with remote on startup | `db/zuko_cli.rs` | — |
| 3.2.5 | Sync notification: "⚡ N new questions available. Run `zuko sync`" on `list`/`daily` | `commands/list.rs`, `commands/daily.rs` | 3.2.4 |

**Contribution flow:**

```
1. Contributor runs `zuko contribute`
2. Interactive wizard generates questions/my-question.toml
3. Contributor opens PR on github.com/jaygurav/zuko
4. Maintainer reviews + merges → question pushed to Turso DB
5. CLI users see sync notification → `zuko sync` pulls new questions
```

**Deliverable:** Clear contribution path. CLI users are notified of new questions and can sync them.

---

### Milestone 3.3 — Polish & Spaced Repetition

> Production hardening and review-based learning.

| # | Task | Files | Depends on |
|---|---|---|---|
| 3.3.1 | Spaced repetition: surface solved problems for review (SM-2 light) | `engine/spaced.rs` | 3.1.1 |
| 3.3.2 | TUI: recommendation badge on suggested questions | `ui/list.rs` | 3.1.7 |
| 3.3.3 | TUI: sync status indicator in footer ("12 new questions available") | `ui/list.rs` | 3.2.5 |

**Deliverable:** Solved problems resurface at optimal review intervals. Sync status visible in TUI.

---

### Phase 3 — Exit Criteria

- [ ] `zuko recommend` returns a scored, explained recommendation in < 1ms
- [ ] `zuko daily` uses recommendation engine for intelligent daily selection
- [ ] `zuko contribute` generates valid question TOML for PR submission
- [ ] CLI detects new remote questions and prompts user to sync
- [ ] Recommendation weights are configurable via config
- [ ] All signals are unit-tested with known input → expected output

---

## Summary Timeline

```
Phase 1 ✅ ━━━━━━━━━━━━━━━━━━━━ DONE
              Core TUI, fuzzy search, sync, init

Phase 2 🔜 ━━━━━━━━━━━━━━━━━━━━
              solve, pick, daily, random, streak,
              status, git integration, user progress DB

Phase 3 🔮 ━━━━━━━━━━━━━━━━━━━━
              recommendation engine, community contributions,
              sync notifications, spaced repetition
```

---

## New File Structure (Target End of Phase 3)

```
src/
├── main.rs
├── types.rs
├── commands/
│   ├── mod.rs
│   ├── init.rs
│   ├── list.rs
│   ├── solve.rs
│   ├── sync.rs
│   ├── config.rs
│   ├── pick.rs          ← Phase 2
│   ├── daily.rs         ← Phase 2
│   ├── random.rs        ← Phase 2
│   ├── status.rs        ← Phase 2
│   ├── recommend.rs     ← Phase 3
│   └── contribute.rs    ← Phase 3
├── config/
│   ├── mod.rs
│   ├── app_config.rs
│   ├── db.rs
│   ├── ui.rs
│   └── zuko_context.rs
├── db/
│   ├── mod.rs
│   ├── zuko_cli.rs
│   └── zuko_user.rs
├── engine/              ← Phase 3
│   ├── mod.rs
│   ├── recommend.rs
│   ├── spaced.rs
│   └── signals/
│       ├── mod.rs
│       ├── topic_gap.rs
│       ├── difficulty.rs
│       ├── momentum.rs
│       ├── freshness.rs
│       └── streak.rs
├── contribute/          ← Phase 3
│   ├── mod.rs
│   └── schema.rs
├── templates/
│   ├── main.java.tera
│   ├── main.js.tera
│   ├── main.py.tera
│   ├── main.rb.tera
│   ├── main.rs.tera
│   └── Readme.md.tera
├── ui/
│   ├── mod.rs
│   └── list.rs
└── utils/
    ├── mod.rs
    ├── bootstrap_solution.rs
    ├── fuzzy_matcher.rs
    ├── git.rs           ← Phase 2
    ├── parse_html.rs
    ├── serde_json_string.rs
    └── ui.rs
```

---

*Last updated: 2026-04-12*
