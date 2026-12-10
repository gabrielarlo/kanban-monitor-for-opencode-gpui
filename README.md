# kanban-monitor-gpui

A native desktop client for the Multi-Agent Kanban Monitor, rebuilt with
[GPUI](https://gpui.rs) and [GPUI Kit](https://gpui-kit.com) in Rust. It talks to
the existing Python kanban server over HTTP; the server, the sweep and the
subagents keep doing the work.

## Run

The Python kanban server must be running (default `http://localhost:8080`):

```bash
# in the multi-agent-kanban-style-test project
docker compose up -d           # or: python3 server.py

# in this project
cargo run
```

The server URL can be changed in Settings; it is stored at
`~/Library/Application Support/kanban-monitor-gpui/config.json` on macOS
(`$XDG_CONFIG_HOME/kanban-monitor-gpui/config.json` elsewhere).

## What it does

- Project registry sidebar (`projects.json`) with add / edit / remove.
- Live board (5 s polling) for the selected project: six columns, task cards
  with type, goal, model, blockers, AC progress, rounds, challenge/review
  summaries, pending questions.
- Agents bar (`board.agents`) and OpenCode sessions sidebar (`sessions.json`).
- Task detail: full plan, verdict, implementation notes, review, questions
  (with option buttons and free-text answers), steer input.
- Mutations through the server API: queue / cancel the next agent, stop,
  re-run a Done ticket, sync specs and archive, archive, delete, edit a
  Backlog ticket, add a task, search tickets, view `specs.md`, settings
  (ticket prefix, retention, model), model selection.
- Destructive actions (delete, archive, sync+archive, project removal) always
  open a confirmation dialog first.
- Toasts for action results and errors.

## Not included (deliberate scope)

- Image attachments (upload / preview / delete) and steer attachments.
- Bulk archived-ticket operations and the archived-tickets browser.
- Model favorites / recent grouping, sound and OS notifications.
- Docker/PWA packaging; this is a desktop binary.

## Architecture

| File | Role |
| --- | --- |
| `src/main.rs` | gpui-kit application + window setup |
| `src/app.rs` | `AppView` state, polling, mutations, modal state |
| `src/api.rs` | typed HTTP client for the Python server (all board calls carry `?project=`) |
| `src/model.rs` | serde models of the server payloads |
| `src/config.rs` | persisted server URL |
| `src/ui.rs` | GPUI rendering: header, sidebar, agents, columns, cards, modals, toasts |

## Checks

```bash
cargo build
cargo test                    # unit tests: payload parsing, request mapping, config
cargo test -- --include-ignored   # also hits a live server on localhost:8080
```
