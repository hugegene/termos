# Finding: where the finder edits files, and what the demo's new scenes need

**Date:** 2026-12-27 · **Machine:** Ubuntu, Linux 6.8.0-155, `tos` built from `main` at commit `9671f72`.

## Question

Two requests depend on what the code does today:

1. **"Remove all manual editing functions in the finder preview pane."** Which code edits files from the finder,
   and which of it is used by something other than the finder? The plan
   [the finder only shows files](../plans/2026-12-27-finder-view-only.md) decides what to delete from this.
2. **A new demo:** the plan in a folder, the finder going into the folder, a word found in the preview, a few
   lines selected and pasted into Claude. Does the finder already do each step, in a way a recording can show?
   The demo's plan, [a demo animation for the README](../plans/2026-11-13-finder-demo-gif.md), depends on it.

## Method

Reading the code, with `grep -n` for `OpenEditor`, `editor::command`, `edit_current`, `editable`, `is_editing`,
`Selection::keys` and `is_dir` in `crates/tos/src` and `crates/finder-core/src`, then the functions around each
match.

## Results

**Editing from the finder, today:**

| Key | Where | What it does | Code |
|---|---|---|---|
| `Enter`, `e` | preview pane | text file: the editor in the preview pane. CSV: the grid, with cell editing. Spreadsheet: the grid, read-only | `edit_current(false)`, `finder/mod.rs` |
| `e` | file list | the same, and focus returns to the list afterwards | `edit_current(true)` |
| `E` | list and preview | the editor for any text file, CSV included | `Action::OpenEditor` |
| `e` `Enter` `a` `A` `d` `D` `u` `Ctrl+s` | CSV grid | edit a cell, add or delete a row or column, undo, save; closing with unsaved changes asks | `finder/grid.rs` |
| (none) | session restore | a finder saved while editing opens the editor again | `server/persist.rs`, `FinderState.editing` |

**The editor is not only the finder's.** `editor::command()` (`server/editor.rs`), which picks `$TOS_EDITOR`,
Neovim with tos's config, nano, or `$VISUAL`/`$EDITOR`/`vi`, has three callers:

```
 ┌ finder preview pane ┐   ┌ tos edit FILE,        ┐   ┌ scroll mode's e,           ┐
 │ Enter, e, E         │   │ tos action edit FILE  │   │ tos action edit-scrollback │
 └──────────┬──────────┘   └───────────┬───────────┘   └─────────────┬──────────────┘
            │ 1 file path              │ 2 file path                 │ 3 scrollback file
            ▼                          ▼                             ▼
          ┌──────────────────────────────────────────────────────────────┐
          │ editor::command(): TOS_EDITOR, Neovim, nano, VISUAL/EDITOR   │
          └──────────────────────────────────────────────────────────────┘
```

Callers 2 and 3 open the editor in a terminal pane of its own, not in the finder.

**The grid is also a viewer.** A spreadsheet opens in it read-only today: arrows move, `v`/`V` or a drag selects
cells, `y` or `Ctrl+c` copies them, `[` `]` change sheet, `o` opens the file in its app, `q` or `Ctrl+e` closes.

**What the demo's new scenes meet:**

- **Folders sort first** in the file list (`entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir)…)` in
  `finder-core/src/lib.rs`), so a new `plans` folder appears at the top, above `index.html`.
- **`/` in the preview** finds as you type and makes the first match from the top of the view the current one
  (`find_key` calls `first_from(top)`).
- **`v` starts its selection at the first line on screen** (`Selection::keys(self.text_top())`), wherever the
  match is. The docs pane does the same (`select_lines` in `docsview.rs`). With a plan short enough to fit in
  the preview, that line is always the plan's title: the selection has nothing to do with what was found.
- **`reel.py`**, the script for the marketing video (not yet committed when this was written), has a tour of its own. It uses
  `record.CLAUDE_PROMPT`, `record.lines_to_first_step`, `record.recording` and waits for `plan.md` in the sample
  folder. It never opens the finder's editor.

## Conclusions

- Removing editing from the finder means removing the three rows of keys above, the grid's editing, and the
  server's handling of an editor pane inside a finder. `editor.rs`, the Neovim config and `TOS_EDITOR` stay,
  for `tos edit` and for editing the scrollback.
- The grid can stay as it is for spreadsheets, and become the same read-only table for CSV.
- "Search for a keyword before selecting a few rows" needs `v` to start at the found line; otherwise the
  recording can only select from the title down. That is a small change to `v`, in the finder's preview and in
  the docs pane.
- The demo's own prompt and file name can change without touching `reel.py`, as long as `record.CLAUDE_PROMPT`
  and `record.lines_to_first_step` stay.
- **Still unknown until recorded:** how long the new tour runs, and which word of Claude's plan the recording
  searches for (the plan's wording changes with every run, so the script has to pick the word from the screen).
