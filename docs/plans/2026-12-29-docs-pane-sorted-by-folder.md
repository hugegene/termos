# Plan: the docs pane's list sorted by folder, then by last modified

**Date:** 2026-12-29 · **Status:** built, for tos 0.4.26 ·
**Issue:** `~/tos-issues`, `2026-12-29-0106-termos-docs-pane-sort-by-folder-then-modified.md` ·
**Related:** [the docs pane](2026-11-17-agent-plan-pane.md), [following's single file](2026-11-27-docs-pane-follow-filter.md),
[back, and the list by folder](2026-12-12-docs-pane-back-and-search.md)

## Decision

The docs pane's list of files is sorted by folder, and within a folder by when each file was last modified, most
recent first. It stays sorted: a file that is modified moves to the first place in its folder. Following is
unchanged: the file the agent wrote last shows alone.

The issue left four things open:

| Question | Choice |
|---|---|
| The folded list turned on by default, or the flat list in this order? | The flat list. Every file shows without unfolding anything. `t` still switches to the list with one folded line per folder, whose files are in the same order. |
| Do the agent's files stay on top? | No, they go into their folders. Following and `f` already lead to the file the agent wrote last. In the list that `t` shows they stay on top, since a folded folder would hide them. |
| The order of the folders | Alphabetical, by the folder's whole path. The top folder's own files go last. Both are as in the list that `t` shows. |
| After `Esc` leaves following's single file, with `following` still in the title | The same sorted list. There is one order, whether following is on or not. |

The time on the right of each line becomes the time the list is sorted by, the file's modification time. Until now
an agent's file showed when the agent wrote it, which would look out of order after you edit the file yourself.

## Example

`docs/plans/a.md` was modified at 10:00, `docs/cli/c.md` at 11:00, `docs/plans/b.md` at 12:00 and `README.md` at
9:00. At 13:00 you save `docs/plans/a.md` in an editor:

```
 before                    after
 ▸ docs/cli/c.md           ▸ docs/cli/c.md
 ▸ docs/plans/b.md         ▸ docs/plans/a.md   ◀ moved to the first place in docs/plans
 ▸ docs/plans/a.md         ▸ docs/plans/b.md
 ▸ README.md               ▸ README.md

 ┌────────┐ 1. saves a.md  ┌─────────────┐ 2. "changed"  ┌──────────────────────────────────┐
 │ editor │ ─────────────▶ │ file system │ ────────────▶ │ tos docs                         │
 └────────┘                │             │ ◀──────────── │ 3. reads each file's time, sorts │
                           └─────────────┘               │ 4. draws the list                │
                                                         └──────────────────────────────────┘
```

Until now `tos docs` watched only the repository's top folder, the agent's files' folders and the open file's
folder; it noticed a change elsewhere when it listed the folder again, up to 20 seconds later. On Linux it now also
watches the folders of the listed files, 200 folders at most (an estimate, enough for a repository's documents).
On macOS it doesn't: the watching library restarts its one event stream for each folder added (from knowledge of
the library, not measured), so there the 20 seconds remain.

## Options considered

- **Turn on the folded list by default.** Its folders start folded, so the files and their order would be hidden
  until you unfold each one.
- **Keep the agent's files on top of the flat list.** The list would then not be sorted by folder first.
- **Sort only while following is off.** Pressing `Esc` and then opening a file would reorder the list under you.
- **Read the files' times on a timer** instead of watching. It would wake an idle pane for nothing.

## Steps

1. `docsview.rs`: `Entry::modified`, read again before each draw by the pass that drops deleted files; `arrange`
   sorts `entries`, keeping the same files open and highlighted, and replaces placing files at the top.
2. The header's age from the modification time; the folders of the listed files watched.
3. Unit tests: the issue's example, a modified file moving, the agent's files in their folders, the highlight
   staying on its file; the tests that relied on newest first updated.
4. An end-to-end test: a file modified on disk moves in the real pane.
5. `docs/cli.md`: the order, and what `t` does.
