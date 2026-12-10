# Project specs - agent onboarding

Read this first. It tells you what this project IS and how to work in it without drifting.

## 1. What this project is

A native desktop client for the Multi-Agent Kanban Monitor, written in Rust with GPUI
and GPUI Kit. It connects to the existing Python kanban server over HTTP and mirrors the
board workflow on the desktop: projects, board columns, task detail, mutations, search,
specs and settings. The Python server, the sweep and the subagents remain the source of
truth and the only thing that moves tasks between agents.

- UI stack: `gpui-kit = "=0.13.0"` (the GPUI Kit facade that pins GPUI, `gpui-base`,
  `gpui-component` and assets), `serde`, `serde_json`, `ureq = "2.12"`.
- Data source: the Python server at `http://localhost:8080` by default
  (`GET /projects.json`, `/sessions.json`, `/api/projects/<id>/board`, and the task APIs).
- No server code lives here. Never change the server from this project.
- No Docker, no web build step, no npm. `cargo run` is the app.

## 2. How to work here (rules)

- **Specs-first:** read this file before planning or implementing. If `openspec/` appears
  later, check it too. Record `Specs read:` in any task card you work on.
- **Keep the server contract:** every board-scoped request must carry `?project=<pid>`.
  Omitting it silently targets the server's local board. Registry calls
  (`/projects.json`, `/api/projects`) and `/api/models`, `/api/sweep-status` are global.
- **gpui-kit is the house library:** reuse its components (`Input`/`InputState`,
  `Textarea`/`TextareaState`, `Button`/`ButtonVariants`, `Checkbox`, themes) before
  hand-writing widgets. Pin the version; GPUI is pre-1.0 and breaks between releases.
- **One goal, one task.** Do not split into parallel tasks. Do not create worktrees. Do
  not commit unless the user asks in that turn.
- **Verification before success:** every change cites command + observed result (exit
  code and relevant output). No citation means unverified.
- **Destructive actions always confirm first:** delete, archive, sync+archive and project
  removal go through the confirm dialog, never a bare click.
- **Blocking IO never runs on the UI thread:** HTTP goes through `ureq` on
  `cx.background_executor()`, and results are applied in `this.update(...)` followed by
  `cx.notify()`.
- **State changes need `cx.notify()`;** mutating a field alone draws nothing.
- **Use `cx.listener`** for handlers that need `&mut self`; plain closures cannot capture
  the view.

## 3. Where things live

| Area | Files |
|------|-------|
| Entry point | `src/main.rs` - `gpui_kit::application().with_assets(...)`, `gpui_kit::init`, `open_window` (1440x920) |
| App state and logic | `src/app.rs` - `AppView`, `POLL_INTERVAL` (5s), polling, mutations, modal state, toasts |
| HTTP client | `src/api.rs` - `Api { base }`, typed methods, `ApiError`, query encoding, mock-server tests |
| Data models | `src/model.rs` - serde models of the server payloads, `Task` helpers, `next_agent_for` |
| Config | `src/config.rs` - server URL persistence |
| Rendering | `src/ui.rs` - header, sidebar, agents bar, columns, cards, every modal, toasts |
| Config file | macOS `~/Library/Application Support/kanban-monitor-gpui/config.json`; Linux `$XDG_CONFIG_HOME/kanban-monitor-gpui/config.json` |

## 4. Board and API contract

Board payload (`GET /api/projects/<pid>/board`):

```
{ "id": "<pid>", "local": true,
  "board": { "updated": ..., "columns": [6 states], "maxAutoRounds": 12,
             "tasks": [ ... ], "agents": [ {id,name,status,task,lastAction} ] } }
```

Task fields are camelCase from `scripts/sync-board.py`: `id, title, state, type, goal,
ownerChain, ac[{text,done}], blockedBy, trigger, hold, model, archived, synced,
questions[{id,text,type,options,answered,answer}], pending, autoRounds, last, plan,
verdict, implNotes, review, done, steer, steerHistory, ...`. Unknown fields are ignored;
nulls deserialize to `Option`/defaults.

Next-agent mapping (never skips a column):

```
Backlog -> kanban-planner      Planned -> kanban-challenger
Challenged -> kanban-editor   In Progress -> kanban-editor
Review -> kanban-reviewer     Done -> none
```

## 5. What you can do (and the endpoints behind it)

- Read board, projects, sessions, sweep status, models, settings, specs, search.
- `POST /api/tasks?project=<pid>` create (title or goal required).
- `POST /api/tasks/<id>/trigger?project=<pid>` queue next agent (body `{agent}`).
- `DELETE /api/tasks/<id>/trigger?project=<pid>` cancel and hold.
- `POST /api/tasks/<id>/stop|restart|sync|archive|edit|answers|steer?project=<pid>`.
- `DELETE /api/tasks/<id>?project=<pid>` delete.
- `POST|PATCH|DELETE /api/projects[/<id>]` registry management.
- `POST /api/settings?project=<pid>` (`ticketPrefix`, `syncedRetentionDays`,
  `attachmentRetentionDays`, `selectedModel`) and `POST /api/models?project=<pid>`.

Server gates still apply and surface as `{error}`: edit only Backlog, delete only non-Done
(or archived Done), archive/sync only Done, steer only non-Done, blocked tasks cannot be
queued.

## 6. UI patterns to follow

- Layout: header (project name, sweep countdown, Search, Add task, Refresh, Specs,
  Settings) over a sidebar (projects + sessions) and the main area (agents bar + six
  columns). Columns are 320px and scroll horizontally; the window can shrink.
- Cards show id, type, title, goal, model, blockers, AC progress, last/rounds,
  challenge/review summaries and per-card actions. Processing cards get the primary border,
  pending cards the warning border.
- One `Modal` enum drives every dialog (`Task`, `Add`, `Search`, `Settings`, `Project`,
  `Specs`, `Confirm`, `Rerun`, `Edit`). Rendering moves the modal out with
  `std::mem::replace`, renders it, then restores it, so listeners still see it later.
- Text inputs are entities created when a modal opens. Read them with `input.read(cx).value()`.
- Long multi-line text is rendered line by line (`multiline` helper): GPUI 0.3 has no
  pre-wrap.
- Toasts stack bottom-right (max 4) and auto-dismiss after 6s.
- Colors come from `cx.theme()` (`background`, `foreground`, `border`, `muted_foreground`,
  `primary`, `danger`, `success`, `warning`, `secondary`, `accent`).

## 7. Implemented features

### Spec: Project registry and selection
- Intent: pick which project's board the desktop app monitors.
- Capabilities: the sidebar lists `projects.json`; the first project is selected when
  nothing is selected; selecting another project reloads its board; add, edit and remove
  are available (remove is registry-only and confirmed).
- Source: initial implementation.

### Spec: Live board
- Intent: mirror the six-column board without the browser.
- Capabilities: polls projects, sessions, sweep status, models, the selected board and its
  settings every 5s; a `fetching` guard prevents overlapping polls; the last good board
  stays visible with a warning line if a refresh fails; archived Done cards stay out of the
  columns; cards group by `board.columns` (falling back to the six known states).
- Source: initial implementation.

### Spec: Agents and sessions
- Intent: show what the agents are doing while the board moves.
- Capabilities: the agents bar lists Planner, Plan Challenger, Editor and Reviewer with
  idle/working state, current task id and last action; the sessions sidebar lists
  `sessions.json` projects and their latest OpenCode sessions.
- Source: initial implementation.

### Spec: Task detail and questions
- Intent: inspect a ticket and answer the planner without leaving the app.
- Capabilities: the task modal shows state, type, goal, owner chain, blockers, all ACs,
  plan, challenger verdict, implementation notes, review findings, done and steer history.
  Open questions get option buttons plus a free-text input each; Send answers posts
  `{answers}` and the planner is re-queued by the server. Steer posts the prompt and
  resets the round counter server-side.
- Source: initial implementation.

### Spec: Card mutations with confirmations
- Intent: run the board from the desktop safely.
- Capabilities: Queue next agent, Cancel, Stop, Re-run Done (with a required steer prompt),
  Sync specs and archive, Archive, Delete, and Backlog Edit. Delete, archive, sync and
  project removal open a confirm dialog naming the target; non-destructive mutations run
  immediately. Every mutation shows a toast and forces a refresh.
- Source: initial implementation.

### Spec: Add, search, specs and settings
- Intent: cover the remaining daily monitor workflows.
- Capabilities: Add task modal (title, goal, AC lines, blocked-by) creates in Backlog;
  Search calls `/api/tasks/search` and opens a result if it is on the board; Specs shows
  `specs.md` for the selected project; Settings edits the server URL (persisted),
  ticket prefix, retention days, attachment retention, the selected model, and the app
  theme. Theme selection lists named themes from the gpui-component ThemeRegistry, applies
  immediately, and persists the concrete theme name in config; legacy `"light"`/`"dark"`
  values map to the default theme for that mode and missing/unknown values fall back to
  the default light theme. The header theme control cycles available themes and its tooltip
  shows the current theme name.
- Source: initial implementation.

## 8. Verification

Run from this directory, with the Python server up for the live test:

```bash
cargo fmt --check
cargo build
cargo test                     # 10 unit tests, 1 ignored live test
cargo test -- --include-ignored # also hits localhost:8080
cargo run
```

Make targets (same gate, plus a review loop):

```bash
make check   # cargo fmt --check && cargo build && cargo test
make dev     # auto-rebuild + relaunch on source changes (review loop)
```

`make dev` requires `cargo-watch` (`cargo install cargo-watch`) and fails with a clear
message when it is missing. WASM verification is out of scope for this pinned gpui-kit/GPUI
desktop (Metal) stack: there is no web/wasm target.

Known limit: visual rendering has no automated check. A gpui-kit headless render test was
attempted but the `#[gpui_kit::test]` macro overflowed the compiler stack even at a raised
recursion limit, so layout is confirmed only by launching the window.

## 9. Deliberately out of scope

Image and steer attachments, bulk archived-ticket operations, the archived-tickets browser,
model favorites and recent grouping, sound and OS notifications, Docker/PWA packaging.
Do not add these without a task that asks for them.

## Spec: Auto-rebuild dev loop for UI review (T-000003)
- Type: FEAT
- Intent: auto-rebuild UI to review or use wasm to verify
- Capabilities (what the project now has):
  - A `Makefile` provides a `dev` target that auto-rebuilds and relaunches the desktop app on source changes (`cargo watch -q -x run`), giving a fast review loop without manual rebuild steps.
  - The `dev` target fails with a clear message when `cargo-watch` is not installed, and the prerequisite (`cargo install cargo-watch`) is documented.
  - A `check` target runs the project verification gate in one command: `cargo fmt --check && cargo build && cargo test`.
  - `specs.md` section 8 (Verification) documents the `make dev` review loop and `make check`, notes the `cargo-watch` prerequisite, and states that WASM verification is out of scope for this pinned gpui-kit/GPUI desktop (Metal) stack (no web/wasm target).
  - No new Rust dependencies; no server/API/model/config contract changes; existing `cargo fmt --check && cargo build && cargo test` gate still passes (exit 0) with cited output.
- For onboarding agents:
  - Read this entry + §1-6 above before planning.
  - Follow gates in §5 for this feature; verify as in §2.
  - Source: T-000003

