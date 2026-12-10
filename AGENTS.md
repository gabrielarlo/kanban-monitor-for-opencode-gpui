# AGENTS.md - kanban-monitor-gpui

Instructions for agents working in this directory. Read `specs.md` first; it describes
what the project is and the contracts it must keep. This file covers how to work here.

## What this is

A native desktop client for the Multi-Agent Kanban Monitor, built in Rust with GPUI and
GPUI Kit (`gpui-kit = "=0.13.0"`). It talks to the existing Python kanban server over
HTTP (default `http://localhost:8080`). No server code lives here, and no npm, Vue,
Docker or web build exists here.

## UI reference

Use the web kanban monitor as the reference for layout and workflow when improving this
client's UI:

- Projects list: https://kanban-monitor.multi-agent-kanban-style-test.orb.local
- Inside a project: https://kanban-monitor.multi-agent-kanban-style-test.orb.local/multi-agent-kanban-style-test

## Ground rules

- **Specs-first:** read `specs.md` before planning or implementing. If `openspec/`
  appears, check it too. Record `Specs read:` in any task card.
- **Use gpui-kit, not raw gpui:** the only UI dependency is `gpui-kit`. Import from
  `gpui_kit::*`, `gpui_kit::prelude::*` or `gpui_kit::component::...`. Never add a direct
  `gpui` dependency or write `gpui::` paths; gpui-kit re-exports GPUI and pins the engine.
- **Keep the server contract:** every board-scoped request carries `?project=<pid>`
  (the `Api` layer appends it). Registry calls and `/api/models`, `/api/sweep-status` are
  global. Omitting the project silently targets the server's local board.
- **Reuse components:** use gpui-kit `Input`/`InputState`, `Textarea`/`TextareaState`,
  `Button`, `Checkbox`, theme colors (`cx.theme()`) and GPUI layout primitives before
  writing a new widget.
- **Confirm destructive actions:** delete, archive, sync+archive and project removal
  always go through the confirm dialog naming the target. Never fire them on one click.
- **No blocking IO on the UI thread:** HTTP runs through `ureq` on
  `cx.background_executor()`; apply results inside `this.update(...)` and call
  `cx.notify()`.
- **State changes need `cx.notify()`;** mutating a field alone draws nothing.
- **Use `cx.listener`** for handlers that need `&mut self`.
- **Keep the build warning-free:** do not leave new compiler warnings (unused imports,
  dead code, unused variables, unreachable matches). Run `cargo build` and fix warnings
  you introduce; remove a pre-existing warning when you touch its code. Warnings that
  cannot be fixed belong in a one-line comment explaining why.
- **One goal, one task.** Do not split into parallel tasks, do not create worktrees, and
  do not commit unless the user asks in that turn.

## Commands

```bash
cargo fmt            # format
cargo fmt --check    # CI-style check
cargo build          # compile
cargo test           # 10 unit tests, 1 ignored live test
cargo test -- --include-ignored   # also hits localhost:8080 (server must be up)
cargo run            # launch the desktop app
```

The first GPUI build is heavy (Metal and the full gpui-kit tree). Start it early.

## Layout

| Path | Role |
| --- | --- |
| `src/main.rs` | gpui-kit application, assets, `init`, 1440x920 window |
| `src/app.rs` | `AppView` state, 5s polling, mutations, modal state, toasts |
| `src/api.rs` | typed HTTP client, `ApiError`, query encoding, mock-server tests |
| `src/model.rs` | serde models of server payloads, `Task` helpers, next-agent mapping |
| `src/config.rs` | server URL persistence |
| `src/ui.rs` | rendering: header, sidebar, agents, columns, cards, modals, toasts |
| `specs.md` | project onboarding and implemented capabilities |

Config lives at `~/Library/Application Support/kanban-monitor-gpui/config.json` on macOS,
`$XDG_CONFIG_HOME/kanban-monitor-gpui/config.json` elsewhere.

## GPUI conventions and pitfalls

- Views are entities: build a plain Rust struct, mutate it, then `cx.notify()`.
- `render` receives `&mut Window` and `&mut Context<Self>`; element trees are rebuilt per
  frame and are cheap, so never cache them.
- Do not hold a context borrow across `.await`; re-acquire through the spawned closure.
- Modals: the `Modal` enum is temporarily moved out with `std::mem::replace` during
  render and restored afterwards, so listeners still see it later. Follow that pattern.
- Text inputs are entities created when a modal opens; read them with
  `input.read(cx).value()`.
- GPUI 0.3 has no pre-wrap: render multi-line text line by line (see `multiline`).
- Pin `gpui-kit`; GPUI is pre-1.0 and breaks between releases. Check gpui.rs and
  gpui-kit.com docs for the pinned version instead of guessing an API.

## Scope boundaries

Deliberately not implemented: image and steer attachments, bulk archived-ticket
operations, the archived-tickets browser, model favorites/recent grouping, sound and OS
notifications, Docker/PWA packaging. Do not add them without a task that asks.

## Verification gate

No task is done without evidence. Run the smallest check that fails if the change is
wrong and cite the command plus the observed result (exit code and relevant output):

- `src/api.rs` change: `cargo test` (request mapping and parsing tests).
- Live behavior: `cargo test -- --include-ignored` with the server running, or a scoped
  `curl` against the endpoint.
- UI change: `cargo build` plus `cargo run` (window opens, no panic). Visual rendering has
  no automated check yet, so say so explicitly instead of claiming it was verified.
- Before reporting done: `cargo fmt --check && cargo build && cargo test` all pass.

## Done checklist

- [ ] `specs.md` read; scope matches the task.
- [ ] Server contract kept (`?project=` on board-scoped calls).
- [ ] gpui-kit components reused; no new dependency without approval.
- [ ] Destructive actions confirmed; blocking IO off the UI thread; `cx.notify()` called.
- [ ] `cargo fmt --check`, `cargo build`, `cargo test` pass with cited output.
- [ ] `specs.md` updated when a capability or contract changed.
