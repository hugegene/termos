# Plan: the docs pane lists an issue queue as todo, doing, done

**Date:** 2026-12-30 · **Status:** built, for tos 0.4.30 ·
**Issue:** `~/tos-issues`, `2026-12-29-2313-termos-docs-pane-todo-doing-done-order.md` ·
**Related:** [the list sorted by folder](2026-12-29-docs-pane-sorted-by-folder.md), [the issue queue](2026-12-27-issue-queue.md)

## Decision

In the folder of `tos chief`'s issue queue, the docs pane lists the files of `todo/` first, then `doing/`, then
`done/`, then everything else as before. Within each folder the most recently modified file is on top, as before.
Alphabetical order put `todo/` last, below the longest group.

The issue left three things open:

| Question | Choice |
|---|---|
| What "latest" means: last modified, or the date in the file's name? | Last modified. It is the time shown on the right of each line, so the order and the times agree, and it is the order in every other folder. In `done/`, the issue finished last is then on top, since its Result is written at the end. |
| Where the order applies | Where the folder the pane lists has `todo/`, `doing/` and `done/` directly in it, all three. The poller makes all three, even when they are empty. |
| The list with one folded line per folder, which `t` shows | The same order. |

## Example

```
 before                               after
 ▸ doing/…-0902-termos-restart….md    ▸ todo/…-0903-termos-restart….md
 ▸ done/…-0849-termos-site….md        ▸ doing/…-0902-termos-restart….md
 ▸ todo/…-0903-termos-restart….md     ▸ done/…-0849-termos-site….md
 ▸ CLAUDE.md                          ▸ CLAUDE.md
```

The poller then starts the issue in `todo/`:

```
 ┌─────────────────┐ 1. moves the file        ┌──────────────────────┐ 2. "changed"  ┌───────────────────────────┐
 │ tos chief poll  │ ───────────────────────▶ │ ~/tos-issues         │ ────────────▶ │ tos docs                  │
 └─────────────────┘    from todo/ to doing/  │ todo/ doing/ done/   │ ◀──────────── │ 3. lists the folder again │
                                              └──────────────────────┘               │ 4. draws it under doing/  │
                                                                                     └───────────────────────────┘
```

## Options considered

- **Read `ISSUES_DIR` from `chief.env`** to know the queue's folder exactly. The pane would depend on the poller's
  settings, and a queue whose setting was turned off or changed would lose its order. The cost of looking at the
  folders instead: a folder that isn't `tos chief`'s but has all three gets this order too.
- **Sort by the date in the file's name.** The times on the right would look out of order: on 2026-12-29 the
  issue named `0902` was modified at 23:12 and the one named `1550` at 15:50.

## Steps

1. `docsview.rs`: `Docs::queue`, set when the pane starts and at each listing; `folder_order`, used by `arrange`
   (the flat list) and `items` (the folded one).
2. Unit tests: the issue's example, a file moved between folders, the folded list, and a folder with only two of
   the three folders keeping alphabetical order.
3. `docs/cli.md`: the order.
