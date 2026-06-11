# Zuko — Product Requirements Document

> *"It's time for you to look inward and begin asking yourself the big questions."* – Zuko

---

## 1. Vision

**Zuko is a Bloomberg Terminal for DSA practice** — a distraction-free, offline-first, terminal-native tool that turns your shell into a focused training ground for algorithms and data structures.

It is intentional, lightweight, and performant. No browser tabs. No bloated GUIs. Just you, your editor, and the problem.

---

## 2. Problem Statement

Current DSA practice tools (LeetCode, NeetCode, etc.) are browser-bound, distraction-heavy, and disconnected from the developer's natural workflow. They don't integrate with version control, can't work offline, and offer no local ownership of progress data.

Developers who treat DSA practice as a discipline — like athletes train — need a tool that respects their time, works in their terminal, and tracks progress through the artifacts they already trust: git commits.

---

## 3. Target User

- **Primary:** Software engineers preparing for interviews or maintaining algorithmic fluency.
- **Secondary:** CS students building daily DSA habits.
- **Tertiary:** Community contributors who submit new questions to the Zuko core problem set.

---

## 4. Design Principles

| Principle | Meaning |
|---|---|
| **Terminal-first** | The CLI is the product. No web dashboard, no Electron wrapper. |
| **Offline-first** | Full functionality without internet. Sync when connected. |
| **Intentional** | Every feature exists to reduce friction or build discipline. No gamification bloat. |
| **Lightweight** | Single binary. Sub-100ms startup. Minimal dependencies at runtime. |
| **VCS-native** | Git is the streak tracker. Commits are the proof of work. |
| **Community-driven** | Anyone can contribute questions to the core set via PR. |

---

## 5. Architecture Overview

```
┌─────────────────────────────────────────────────┐
│                   zuko CLI                       │
│  ┌───────────┐ ┌──────────┐ ┌────────────────┐  │
│  │  Commands  │ │ TUI (rat │ │  Recommendation│  │
│  │  init/list │ │ atui)    │ │  Engine        │  │
│  │  solve/sync│ │          │ │                │  │
│  │  pick/daily│ │          │ │                │  │
│  └─────┬─────┘ └────┬─────┘ └───────┬────────┘  │
│        │             │               │           │
│  ┌─────▼─────────────▼───────────────▼────────┐  │
│  │           Local Data Layer                  │  │
│  │  ┌──────────────┐  ┌───────────────────┐   │  │
│  │  │ questions.db  │  │    user.db        │   │  │
│  │  │ (libsql      │  │ (SQLite, in       │   │  │
│  │  │  replica)     │  │  project dir,     │   │  │
│  │  │  ~/.zuko/db/  │  │  VCS-trackable)   │   │  │
│  │  └──────┬───────┘  └───────────────────┘   │  │
│  └─────────┼──────────────────────────────────┘  │
│            │ sync (when online)                   │
│  ┌─────────▼──────────────────────────────────┐  │
│  │       Remote: Turso DB (read-only replica)  │  │
│  └────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────┘
```

**Two databases, strict separation:**

| DB | Scope | Location | Sync |
|---|---|---|---|
| `questions.db` | Problem set (read-only for user) | `~/.zuko/db/zuko.db` | Turso remote replica |
| `user.db` | Config, preferences, progress, streaks, solve history | `<project_root>/.zuko/user.db` | Optionally tracked by git (VCS) |

**Why `user.db` lives in the project directory:**

- SQLite is file-based — a single small file containing only user-specific lightweight data.
- Stored at `<project_root>/.zuko/user.db`, relative to the project created by `zuko init`.
- Since it's just a file, it can be committed to git alongside solution code, making streaks and progress portable and verifiable through version control.
- Users choose whether to `.gitignore` it (private) or commit it (portable/verifiable).
- Contains: user preferences, editor config, language preferences, difficulty setting, solve records, streak data, skip history.

---

## 6. Feature Inventory

### Phase 1 — Core Terminal Experience (DONE)

| Feature | Status | Description |
|---|---|---|
| `zuko init` | ✅ Done | Interactive setup wizard (name, language, editor, difficulty, git) |
| `zuko list` | ✅ Done | Full-screen TUI with fuzzy search, topic/difficulty filters, question preview |
| `zuko sync` | ✅ Done | Sync local replica from Turso remote |
| Fuzzy search | ✅ Done | nucleo-matcher powered instant search across questions and topics |
| HTML→TUI rendering | ✅ Done | Parse LeetCode HTML content into styled ratatui lines |
| Config persistence | ✅ Done | TOML config at `~/.zuko/config.toml` |
| Question data model | ✅ Done | Title, slug, content, difficulty, topics, hints, examples, similar questions |
| UI theming | ✅ Done | Dark theme with orange highlights, Bloomberg-inspired density |
| Topic filter popup | ✅ Done | Ctrl+T overlay with fuzzy topic search |
| Difficulty filter popup | ✅ Done | Ctrl+D overlay for Easy/Medium/Hard/All |
| Template scaffolding | 🔧 Drafted | Tera templates for Rust, Python, Java, JS, Ruby (code commented out) |

### Phase 2 — Solve Loop & Progress Tracking

| Feature | Priority | Description |
|---|---|---|
| `zuko solve <slug>` | P0 | Bootstrap problem directory: `topic/slug/lang/main.ext` + `README.md` from templates |
| `zuko pick` | P0 | Random question from current filters. `--topic`, `--difficulty` flags |
| `zuko daily` | P0 | Deterministic daily question (hash of date + user seed). Shows same question all day |
| User DB (`user.db`) | P0 | Project-local SQLite: config, preferences, solves, skips — VCS-trackable |
| Streak tracking | P0 | Calculate current/longest streak from solve timestamps. Display in `zuko status` |
| `zuko status` | P1 | Dashboard: current streak, total solved, solve distribution by topic/difficulty |
| Git integration | P1 | Auto `git init` per problem dir, auto-commit on solve, streak = commit history |
| `zuko config` | P1 | View/edit config without re-running init. `zuko config set editor vim` |
| Solve confirmation | P1 | Mark a problem solved from the TUI (Enter on selected question) |

### Phase 3 — Recommendation Engine & Community Contributions

| Feature | Priority | Description |
|---|---|---|
| Recommendation engine | P0 | Lightweight, local-only algorithm (see §7) |
| `zuko recommend` | P0 | Surface next-best question based on recommendation engine |
| Daily recommendation | P0 | Combine daily determinism with recommendation weights |
| Random mode | P1 | `zuko random` — true random from unsolved pool, ignoring recommendation |
| `zuko contribute` | P1 | Scaffold a new question in standard format for submission to Zuko core |
| Sync notification | P1 | Detect when remote DB has new questions, prompt user to `zuko sync` |
| Spaced repetition hints | P2 | Surface previously-solved problems for review at optimal intervals |

---

## 7. Recommendation Algorithm

### Design Constraints

- **No ML frameworks.** Pure algorithmic. Runs in <1ms on any machine.
- **No network calls.** All data is local.
- **Transparent.** User can understand why a question was recommended.

### Algorithm: Weighted Score Ranking

Each unsolved question gets a score. Highest score = next recommendation.

```
score(q) = w_topic × topic_gap(q)
         + w_diff  × difficulty_progression(q)
         + w_sim   × similar_momentum(q)
         + w_fresh × freshness(q)
         + w_streak × streak_bonus(q)
```

#### Signals

| Signal | Weight | Logic |
|---|---|---|
| `topic_gap` | 0.35 | Prioritize topics the user has solved the fewest in. Balances coverage. |
| `difficulty_progression` | 0.25 | If user mostly solves Easy, nudge toward Medium. Tracks readiness per topic. |
| `similar_momentum` | 0.15 | If user just solved a question, boost its `similar_question_list` and `next_challenges`. |
| `freshness` | 0.15 | Questions never attempted score higher. Decays for recently-skipped. |
| `streak_bonus` | 0.10 | During active streaks (3+ days), increase difficulty weight slightly. |

#### Daily Question

```
daily_seed = hash(date_string + username)
candidates = top_20_by_score(unsolved_questions)
daily_index = daily_seed % candidates.len()
daily_question = candidates[daily_index]
```

Same question all day. Changes at midnight local time. Deterministic per user.

#### Data Required (from `user.db`)

```sql
-- user.db — lives at <project_root>/.zuko/user.db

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
    solved_at TEXT NOT NULL,          -- ISO 8601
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
```

Since `user.db` is a single lightweight SQLite file in the project directory, it can optionally be committed to git — making streaks and progress verifiable via VCS history.

---

## 8. Community Question Contributions

Zuko's question database is maintained centrally (Turso remote). Community members contribute by submitting new questions to the Zuko project — not by running their own separate packs.

### Contribution Flow

```
Contributor                    Zuko Project                  CLI Users
─────────────────────────────────────────────────────────────────────────
1. `zuko contribute`       →   Scaffolds question TOML
2. Opens PR on GitHub      →   Submitted for review
3.                             Maintainer reviews + merges
4.                             Question pushed to Turso DB
5.                                                           `zuko sync`
                                                              detects new
                                                              questions,
                                                              pulls them
```

### Question Submission Format

`zuko contribute` generates a TOML file in a standard schema that the contributor includes in a PR to the Zuko repository:

```toml
title = "Two Sum"
title_slug = "two-sum"
difficulty = "Easy"
topics = ["array", "hash-table"]
content = """
Given an array of integers nums and an integer target...
"""
hints = ["Try using a hash map.", "Think about complement."]
example_testcases = ["[2,7,11,15]\n9", "[3,2,4]\n6"]
similar_questions = ["three-sum", "two-sum-ii"]
source = "original"       # or "leetcode", "codeforces", etc.
author = "github-username"
```

### Sync Notification

When the remote Turso DB has newer questions than the local replica, the CLI detects the version delta and prompts:

```
⚡ 12 new questions available. Run `zuko sync` to update.
```

This check happens passively on `zuko list` / `zuko daily` startup (non-blocking, best-effort when online).

---

## 9. CLI Command Reference (Full Target)

```
zuko init                        # Interactive setup
zuko list                        # TUI browser with fuzzy search
zuko solve <slug>                # Scaffold and open problem
zuko pick [--topic] [--diff]     # Random from filters
zuko daily                       # Today's recommended question
zuko recommend                   # Next-best question from engine
zuko random                      # True random from unsolved
zuko status                      # Streak, stats, progress dashboard
zuko sync                        # Sync question DB from remote
zuko config [get|set] <key> <v>  # View/edit configuration
zuko contribute                  # Scaffold a question for PR submission to Zuko core
```

---

## 10. Non-Goals (Explicit)

- **No code execution / judge.** Zuko is a practice organizer, not an online judge.
- **No leaderboards / social features.** Progress is private by default.
- **No web UI.** Terminal is the interface.
- **No accounts / authentication.** Everything is local-first.
- **No subscription / payment.** Free and open-source.

---

## 11. Technical Constraints

| Constraint | Requirement |
|---|---|
| Binary size | < 15 MB (release, stripped) |
| Startup time | < 100ms to first paint |
| Memory | < 50 MB resident during TUI |
| Offline | All features except `sync` work without network |
| Platforms | macOS, Linux. Windows via WSL. |
| Rust edition | 2024 |

---

## 12. Success Metrics

| Metric | Target |
|---|---|
| Daily active users (self-reported / GitHub stars proxy) | 500 in 6 months |
| Average streak length | 7+ days |
| Question DB size | 2000+ problems across 20+ topics |
| Community-contributed questions merged | 200+ in first year |
| Binary startup time | < 100ms |
| Crash rate | 0 panics in normal operation |

---

## 13. Security Requirements

- **No hardcoded secrets in source.** DB tokens via environment variables or encrypted config.
- **Read-only remote replica.** Users cannot write to the shared question DB.
- **SQL injection prevention.** All queries use parameterized bindings (already implemented for `zuko_cli.rs`).
- **No telemetry.** Zero data leaves the user's machine unless they explicitly `sync`.

---

*Last updated: 2026-04-12*
