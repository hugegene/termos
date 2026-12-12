# Finding a word in the finder's preview and in the docs pane's open file

**Status:** built (2026-12-12). The user answered "yes" to writing the plan and "build after the plan" ·
**Date:** 2026-12-12 · **Related:** [selecting and copying in the preview](2026-11-21-preview-select-copy.md),
[the docs pane's `/` by title and text](2026-12-12-docs-pane-back-and-search.md) · **Finding:**
[which keys are free, and what the panes draw](../findings/2026-12-12-find-keys-and-preview-lines.md)

**Changes:**
- **2026-12-12, while building,** a few details differ from the first draft; the text below has been updated to
  match:
  - **The docs pane highlights only in a file opened from a match in its text.** A file opened by its path or
    title, such as `/plans` `Enter`, shows no highlights and keeps the title it had: `/plans · 2 of 3 · Esc lists`.
    Highlighting `plans` all over a file found by its path was noise, and hid that title.
  - **The count says "match":** `match 2 of 3`, not `2 of 3`, which the docs pane already uses for files.
  - **The preview's status bar** offers `/ find` with its other keys. After `Enter` it says
    `n next · N previous · Esc clear · / find again`.
  - **`n` in the docs pane with nothing found** says how: `/ and a word, then n and N go through it`.

## Summary

On 2026-12-12 the user asked: "on finder preview and doc plane, can i search for a word". Today:
- **The finder's preview can't search.** `/` filters the file list by name, and does nothing in the preview.
- **The docs pane's `/` finds files,** by path, title and text. `Enter` opens a file scrolled to the first line
  with the word, but nothing is highlighted, and nothing goes to the next place.

**Decision:** the same three keys in both panes, the keys copy mode already uses:

| Key | Finder's preview | Docs pane, file open |
|---|---|---|
| `/` | find in the preview; every match is highlighted as you type | as today: finds files; the open file's matches are highlighted under the box as you type |
| `Enter` | keep the matches | as today: open the highlighted file; a match in its text is now highlighted |
| `n` / `N` | next / previous match, round to the start at the end | the same |
| `Esc` | while typing: cancel and scroll back; after: clear the highlights; then, as today, focus the list | clear the highlights; then, as today, list the files |

- **What matches:** the typed text, case ignored. If the text has several words and they never appear together
  in that order, each word is matched on its own, as the docs pane's file search does.
- **Which matches show:** every match is yellow, and the current one is orange. The header says where you are:
  `/osc 52 · match 2 of 3`.
- **The docs pane, with a file open:** the open file now comes right after the matches by name and title, and
  before other files' matches in the text. So `/osc 52` `Enter` stays in the open file and finds it there, unless
  a file is named like it.
- **The code is shared:** one new file, `crates/tos/src/server/finder/find.rs`, used by both panes, as
  `select.rs` is for selecting.

## Walking through it

**In the finder's preview.** The finder shows `crates/tos/src/server/copy.rs`; it has "search" 16 times.

```
1. → focuses the preview     ┌─ copy.rs   rust · 9.3 KB ──────────────────────────┐
2. press /                   │  1 │ //! Copy mode: …, select, search, and copy …   │
3. type s, e, a, r, c, h     └────────────────────────────────────────────────────┘
                                            │ each letter
                                            ▼
                             ┌─ copy.rs   /search▏ · match 1 of 16 ─────────────┐
                             │  1 │ //! Copy mode: …, select, [search], and …      │  [ ] current: orange
                             │  7 │ use alacritty_terminal::term::{search}::…      │  { } others: yellow
                             └────────────────────────────────────────────────────┘
4. Enter keeps them; the status bar says "n next · N previous · Esc clear · / find again"
5. n → "match 2 of 16" on line 7; the view scrolls only when the next match is off screen
6. Esc clears the highlights; a second Esc goes back to the file list, as today
```

- **While typing,** the view jumps to the first match at or below the top line when you pressed `/`. `Esc`
  while typing puts the view back there.
- **Line numbers** in the gutter aren't searched, as they aren't selected.
- **A new file clears it,** as it clears a selection. The same file changing on disk, or the pane changing
  width, finds again and keeps the current match.

**In the docs pane.** `docs/plans/2026-11-21-preview-select-copy.md` is open; it has "OSC 52" 3 times. Fifteen
other Markdown files have it too.

```
┌─ docs pane ───────────────────────────────────────────────┐
│ /osc 52▏ · 0 of 189 · 16 in the text · Enter opens · Esc … │
│ ▸ docs/plans/2026-11-21-preview-select-copy.md     ◀ 1.   │  the open file, first among text matches
│     …copies with [OSC 52], which tos passes on…            │
│ ▸ docs/cli.md                                             │
│ ──────────────────────────────────────────────────────────│
│ ▾ docs/plans/2026-11-21-preview-select-copy.md            │
│   … highlighted live, scrolled to the first match …       │
└───────────────────────────────────────────────────────────┘
1. Enter: the box closes; the file stays, its 3 matches highlighted:  /osc 52 · match 1 of 3 · n next · N previous · Esc clears
2. n, n: "match 2 of 3", "match 3 of 3"; n again goes round to "match 1 of 3"
3. Esc clears the highlights; a second Esc lists the files, as today
```

- **From the list,** with nothing open, `/osc 52` `Enter` on `docs/cli.md` opens it at the first match, as
  today, now highlighted, with `n` to go on.
- **`/agent` from an open file** still opens `docs/plans/2026-11-17-agent-plan-pane.md`: a match by name comes
  first. It opens without highlights, since it matched by its path, not its text.

## How the parts fit

The finder runs inside the `tos` server. The docs pane is its own process, `tos docs`, in a pane of its own. Both
are built from the same source, so `find.rs` goes in both, as `select.rs` and `markdown()` already do.

```
 your terminal
     │ 1. key: "/" then letters, "n"
     ▼
┌─ tos client ─┐ 2. key over the socket   ┌─ tos server ───────────────────────────────────────────┐
│              │ ───────────────────────▶ │ focus on a preview:                                      │
└──────────────┘                          │   3a. Finder::handle_key → find.rs: matches in its lines │
       ▲                                  │   4a. render_preview: lines, then highlights, then the   │
       │ 5. the screen                    │       selection                                          │
       └───────────────────────────────── │ focus on the docs pane:                                  │
                                          │   3b. the key's bytes go to the docs pane's terminal ─┐  │
                                          └───────────────────────────────────────────────────────┼──┘
                                                                                                  │
                                          ┌─ docs pane: `tos docs`, its own process ─────────────▼──┐
                                          │   4b. Docs::key → find.rs over the open file's lines     │
                                          │   5b. draw_open / draw_box: lines, highlights, selection │
                                          └──────────────────────────────────────────────────────────┘
```

## Where it works

- **Finder's preview:** anything shown as text. That is code and plain text, Markdown, HTML, CSV and sheets as
  tables, Word and PowerPoint, a PDF's text (`t`), and folder listings.
- **Not on pictures,** video frames or a PDF's pages: `/` says so (`t shows the PDF's text`). Not in Neovim or
  the grid editor, which have their own search.
- **Docs pane:** the open file.

**Limits** (from [the finding](../findings/2026-12-12-find-keys-and-preview-lines.md)):
- It finds what is drawn, so a phrase wrapped onto the next line isn't found.
- A match past the pane's right edge, in a long line of code, counts but its highlight is off screen.
- A text file is searched in its first 2 MiB, as much as the preview shows.
- A PDF is searched in the pages loaded so far, 100 at a time.
- Finding takes a few milliseconds on the largest preview (an **estimate**). It runs once per typed letter, new
  file or width, never on every draw.

## Options considered

- **In the docs pane, `/` with a file open searches only that file,** as in `less`, and the box of files goes.
  This is simpler, but it drops the box built earlier today: going to another file would need `Esc` first.
- **A second key for finding in the open file,** such as `?` or `Ctrl+f`. In copy mode `?` is backward search
  and `Ctrl+f` is page down, and the docs pane would have two search keys to tell apart.
- **The open file always first in the box.** Then `/readme` `Enter` from an open file that mentions readme
  would stay there instead of opening `README.md`, which breaks what `/` does today.
- **Keep the search when the finder moves to another file,** as Vim keeps its pattern, so browsing highlights
  the word in every file. That could surprise: nothing else in the preview outlives the file. It can be added
  later if wanted.
- **Regular expressions, as copy mode has.** The docs pane's search and both filters take plain text, case
  ignored, so this does too.
- **Words only, never the phrase.** Then `fn main` would light up every `fn`. Matching the phrase first, and
  each word only when the phrase isn't there, gives both.

## Steps

1. **`crates/tos/src/server/finder/find.rs`:**
   - the matches in a set of lines: the phrase, else each word, case ignored, by display column after the gutter;
   - the current match, `n` and `N` going round, and keeping the current match when lines are found again;
   - drawing the highlights over a buffer;
   - the scroll that brings a line on screen with two lines above it.

   Unit tests: phrase and words, case, wide characters, the gutter, going round, drawing.
2. **The finder's preview** (`crates/tos/src/server/finder/mod.rs`):
   - `/` with typing, `Enter`, `Esc` and `Backspace`;
   - `n`, `N`, and `Esc` to clear;
   - the header (`/search▏ · match 1 of 16`) and the status bar's hints;
   - finding again when the view or a PDF's text changes;
   - clearing on another file.

   Unit tests in the same file.
3. **The docs pane** (`crates/tos/src/docsview.rs`):
   - replace today's scroll-to-the-line (`find`, `line_with`) with `find.rs`;
   - `n`, `N`, and `Esc` to clear;
   - the title line;
   - the live highlights under the box;
   - the open file placed after names and titles in the box.

   Update its unit tests and add new ones.
4. **Docs:** the keys in `docs/cli.md` (the docs pane) and `README.md` (the finder).
5. **Checks:** `cargo fmt -p tos -p finder-core`, `cargo clippy --no-deps -p tos -p finder-core --all-targets -- -D
   warnings`, `cargo test --workspace`.
