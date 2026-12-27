# Plan: the finder only shows files

**Status:** built 2026-12-27, not released · **Date:** 2026-12-27 · **Asked for by you:** "remove all manual editing functions in the
finder preview pane".

**Finding:** [where the finder edits files](../findings/2026-12-27-finder-editing-and-demo.md)

## Decision

**The finder stops editing files. Its preview pane shows a file, finds words in it, and copies from it.** Nothing
in the finder changes a file's contents any more.

Take `sales.csv`, selected in the finder, with focus in the preview:

| You press | Before | After |
|---|---|---|
| `Enter` | the grid opens; `e` edits a cell, `Ctrl+s` saves | the grid opens, as a table to move around in: `v` selects cells, `y` copies them, `q` closes |
| `e`, `a`, `A`, `d`, `D`, `u` in the grid | edit, add, delete, undo | nothing |
| `Ctrl+s` in the grid | saves the file | what `Ctrl+s` does everywhere else: scroll mode |
| `E` | Neovim opens `sales.csv` as text | nothing |

And `README.md`:

| You press | Before | After |
|---|---|---|
| `Enter` or `e` in the preview | Neovim (or nano) opens in the preview pane | a one-line message: "the finder doesn't edit files: o opens it in its default app" |
| `e` in the file list, `E` anywhere | the same editor | nothing |
| `o` | opens it in its default app | unchanged |

```
 ┌ finder tab ────────────────────────────────────────────────────────────┐
 │ ┌ file list ───────────┐   ┌ preview pane ───────────────────────────┐ │
 │ │ arrows, / filter     │   │ text, Markdown, PDF, picture, video,    │ │
 │ │ m menu: rename, new, │   │ Word, spreadsheet                       │ │
 │ │   delete, copy path  │   │ / find · v select · y copy · o app      │ │
 │ │ o app                │   │ Enter: the grid, for CSV and sheets     │ │
 │ └──────────────────────┘   │ (removed: the editor, cell editing)     │ │
 │                            └─────────────────────────────────────────┘ │
 └────────────────────────────────────────────────────────────────────────┘
```

**What stays, on purpose:**

- **`tos edit FILE`, `tos action edit FILE` and scroll mode's `e`** (edit the scrollback). They open an editor in
  a terminal pane of its own, not in the finder's preview. So `TOS_EDITOR`, the Neovim config tos carries and
  the nano fallback stay, for them.
- **The file menu** in the file list (`m` or right-click): rename, new file, new folder, delete, copy name or
  path. It manages files; it never changed what is inside one.
- **The grid**, as a table: moving, selecting cells, copying, changing sheet, `o`.
- **`o`**, which is now how a file gets edited from the finder: in its default app.

**One addition, which the new demo needs:** after `/` finds a word in the preview, **`v` starts its selection at
the found line**, when that line is on screen. Until now `v` always started at the first line on screen,
whatever was found. The docs pane's `v` gets the same rule, since its find and its selection are the same code.
With nothing found, `v` starts at the first line on screen, as before.

## Options considered

| Option | Chosen | Why |
|---|---|---|
| Remove the editor and cell editing from the finder; keep the grid as a read-only table | **yes** | It is what you asked for, and the grid is how you copy cells out of a CSV or a spreadsheet. |
| Also remove the grid | no | Spreadsheets already open in it read-only, to copy cells. That is viewing, not editing. |
| Also remove `tos edit` and the scrollback editor | no | They are not in the finder's preview pane. `tos edit` is also part of the command line that zellij users expect. Say so if you want them gone too. |
| Also remove the file menu (rename, new, delete) | no | It is in the file list, and it doesn't edit a file's contents. Say so if you want it gone too. |
| `Enter` in a text preview does nothing at all | no | People who edited that way would get no answer. One line pointing to `o` costs nothing. |

## Steps

1. **`finder/mod.rs`:** remove `Action::OpenEditor`, the fields for the editor pane, `editor_opened`,
   `editor_closed`, `editable`, the `E` and `e` keys. `Enter` in the preview opens the grid for CSV and
   spreadsheets, else shows the message. The captions lose "Enter edit"; a CSV's says "Enter grid".
2. **`finder/grid.rs`:** every grid is read-only. Remove cell editing, rows and columns, undo, saving and the
   "unsaved changes" question.
3. **`server/`:** remove `open_editor`, the editor pane inside a finder (layout, focus, closing, keys) and
   reopening it when a session is restored. `list-panes -j` loses `editor_pane`.
4. **`finder-core`:** remove `Kind::is_editable` if nothing uses it.
5. **`v` at the found line:** `finder/mod.rs` and `docsview.rs`, with a test for each.
6. **Tests:** remove the tests of editing from the finder; the tests of which editor is picked (nano,
   `$VISUAL`) move to `tos edit`, which still uses that code.
7. **Docs:** `README.md` (what tos replaces, the finder's keys, optional programs), `site/index.html`,
   `scripts/release-README.md`, `docs/cli.md` (`editor_pane`). Older plans that describe editing in the finder
   get a line saying this plan replaced that part.
8. **Check:** `cargo test --workspace`, clippy for Linux and macOS, `cargo fmt -p tos -p finder-core --check`,
   the command docs test.

## Result (2026-12-27)

All eight steps are done. The checks, run on the user's Linux machine with `--offline`:

| Check | Result |
|---|---|
| `cargo test --workspace` (from a `tos` pane, so with `env -u TOS_SESSION -u TOS_PANE_ID`) | all pass: `tos` unit tests 186 (1 ignored), `tests/e2e.rs` 55 (3 ignored), `tests/chief.rs` 3, `finder-core` 42, `alacritty_terminal` 132 and 45 |
| the ignored tests that need real editors, `real_neovim` and `real_nano`, run by name | both pass, now through `tos edit` |
| `cargo clippy --no-deps -p tos -p finder-core --all-targets -- -D warnings`, for Linux and for `aarch64-apple-darwin` | clean |
| `cargo fmt -p tos -p finder-core --check` | clean |
| the command docs test, `cli_docs_are_current` | passes; no command's help text changed |

`cargo build --release` was run, so the `tos` on this machine's `PATH` is the new one. A session that was
already running keeps the old server, and so the old keys, until it is restarted.

The demo was recorded again with this build:
[the plan in a folder, found and copied in the finder](2026-11-13-finder-demo-gif.md).

## Not decided here

- **A release.** `tos` 0.4.21, the latest release, still edits in the finder. Nothing here bumps the version.
