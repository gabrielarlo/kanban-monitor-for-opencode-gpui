# UI reference

Reference pages for the Multi-Agent Kanban Monitor web UI:

- Projects list page: https://kanban-monitor.multi-agent-kanban-style-test.orb.local
- Inside a project: https://kanban-monitor.multi-agent-kanban-style-test.orb.local/multi-agent-kanban-style-test

> Status: the live pages were unreachable when this file was written (both `curl` and
> Playwright navigation timed out against `*.orb.local`), so this description is derived
> from `specs.md` and the desktop client in `src/ui.rs`, not from a fresh capture of the
> web pages. Re-capture with Playwright once the web stack is running and correct it.

## Projects list page

The entry screen: a project registry.

- Header: product name and the selected project name, a live dot with the sweep
  countdown, and the global actions (Search, Add task, Refresh, Specs, Settings, theme
  toggle).
- Sidebar: the `projects.json` registry, one row per project (name, then id), the
  selected row highlighted. Add and edit project actions sit in the sidebar header.
  Below the projects, the OpenCode sessions list (`sessions.json`) grouped by project,
  up to eight recent session titles each.
- Main area: empty state ("No projects registered. Add one to start monitoring.") with
  an Add project action until a project exists.

## Inside a project

The board screen for the selected project.

- Agents bar: one compact card per agent (Planner, Plan Challenger, Editor, Reviewer)
  with idle/working state, the current task id and the last action.
- Board: six columns in workflow order (Backlog, Planned, Challenged, In Progress,
  Review, Done), 320px wide, scrolling horizontally, each column scrolling vertically
  with a count in its header.
- Task cards: id and type badge, processing or pending border, pending-question count,
  title and goal (clamped), model, blockers, AC progress, last action and round count
  (`N/maxAutoRounds`), challenge verdict, review summary, and icon actions (Preview,
  Queue next agent, Cancel, Re-run, Sync, Archive, Delete) as applicable.
- Task detail modal: state and type, goal, owner chain, blockers, every AC with
  done markers, plan, challenger verdict, implementation notes, review findings, done
  and steer history, open questions (option buttons plus a free-text answer each) and
  a steer input, with footer actions.
- Other modals: Add task, Search tickets, Settings, Project add/edit, Specs, Confirm
  (destructive actions), Re-run and Edit.
- Toasts: bottom-right, at most four, auto-dismissing after six seconds.
