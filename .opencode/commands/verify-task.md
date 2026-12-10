---
description: Verify one or more kanban tickets are fully implemented, and fix the gaps
---

Verify fully implemented tickets. Ticket numbers: $ARGUMENTS

Read `specs.md` first, then work through the tickets one at a time.

## 1. Resolve each ticket

Split `$ARGUMENTS` on commas, trim whitespace, drop empties and duplicates.
Normalize each number: strip any `T-` prefix, zero-pad to 6 digits, then match
`kanban/T-<NNNNNN>-*.md`. If a number matches no file, say so and skip it; do
not guess a different ticket. If nothing resolves, stop and ask.

## 2. Check it is fully implemented

For each resolved ticket file:

- Read the whole ticket: Goal, Acceptance criteria, Plan.
- Read the ticket's State. If it is not Done/Review/In Progress, report the
  state and ask whether to continue instead of silently proceeding.
- For every acceptance criterion, find the actual code that implements it and
  the check that proves it. Verify behavior, not just that some code exists:
  entry point reachable, gates (validation, loading/error, confirmation),
  authorization, real persisted effect, and the affected scope (callers,
  dependents, children, events).
- Grep for the ticket's touched surface; a criterion is only satisfied if the
  implementation is complete and consistent, not partial or stubbed.

## 3. Fix the gaps

For each unmet or partially met criterion, implement the smallest complete
change that satisfies it, keeping the project's existing patterns (gpui-kit
components, `?project=` on board-scoped calls, background IO, `cx.notify()`,
confirm dialogs for mutations). Update callers, tests and fixtures the change
reaches. Do not add features the ticket did not ask for. Do not change the
ticket's State or run kanban state transitions; that belongs to the kanban
agents.

If a gap is ambiguous, conflicts with another ticket, or needs a design
decision, stop and ask instead of guessing.

## 4. Verify and report

Run the project gate and cite the output:

```bash
cargo fmt --check && cargo build && cargo test
```

For UI gaps also run `cargo run` and say explicitly what was verified visually
and what has no automated check. For api gaps prefer `cargo test` and a scoped
`curl` when the server is up.

Report per ticket: resolved file, each AC with satisfied / fixed / still open,
the commands run with their results, and anything left for the user. Leave
ticket AC checkboxes and notes as they are unless the user asks to update them.
