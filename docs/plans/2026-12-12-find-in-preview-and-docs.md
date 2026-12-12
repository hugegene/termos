# Finding a word in the finder's preview and in the docs pane's open file

**Status:** built (2026-12-12), and changed the same day after 0.4.14: see the first entry under Changes. The user
answered "yes" to writing the plan and "build after the plan", and "yes" to the change ·
**Date:** 2026-12-12 · **Related:** [selecting and copying in the preview](2026-11-21-preview-select-copy.md),
[the docs pane's `/` by title and text](2026-12-12-docs-pane-back-and-search.md) · **Finding:**
[which keys are free, and what the panes draw](../findings/2026-12-12-find-keys-and-preview-lines.md)

**Changes:**
- **2026-12-12, after 0.4.14: in the docs pane, `/` with a file open finds in that file only,** exactly as in
  the finder's preview. To find files, `Esc` back to the list, then `/`. The user asked how to find a word in the
  single file the pane was showing. What 0.4.14 built didn't work in practice: `/` over an open file still
  searched every file, and the open file came after every file whose path or title matched. Ordinary words match
  paths often: in this repository's 192 Markdown files, "scroll" matches 11 paths and "finder" 30
  ([finding](../findings/2026-12-12-docs-pane-words-match-paths.md)). So `/scroll` `Enter` opened another file.
  The box of files over the open file goes. The text below describes the change; the option it replaces is under
  Options considered.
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
| `/` | find in the preview; every match is highlighted as you type | the same, in the open file. From the list, as before: finds files |
| `Enter` | keep the matches | keep the matches. From the list: open the highlighted file; a match in its text is now highlighted |
| `n` / `N` | next / previous match, round to the start at the end | the same |
| `Esc` | while typing: cancel and scroll back; after: clear the highlights; then, as today, focus the list | the same; then, as today, list the files |

- **What matches:** the typed text, case ignored. If the text has several words and they never appear together
  in that order, each word is matched on its own, as the docs pane's file search does.
- **Which matches show:** every match is yellow, and the current one is orange. The header says where you are:
  `/osc 52 · match 2 of 3`.
- **The docs pane, with a file open:** `/` finds only in that file. Finding files is `/` from the list, so `Esc`
  first. Finding stops following, as selecting does, so the agent's next file doesn't replace the one you're
  reading; `f` follows again.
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
1. press /, type osc 52      ┌─ docs pane ─────────────────────────────────────────────────┐
                             │ /osc 52▏ · match 1 of 3 · Enter keeps · Esc cancels         │
                             │ ▾ docs/plans/2026-11-21-preview-select-copy.md               │
                             │   … copies with [OSC 52], which tos passes on …              │  [ ] current: orange
                             │   … {OSC 52} sequence …                                      │  { } others: yellow
                             └──────────────────────────────────────────────────────────────┘
2. Enter keeps them:  /osc 52 · match 1 of 3 · n next · N previous · Esc clears
3. n, n: "match 2 of 3", "match 3 of 3"; n again goes round to "match 1 of 3"
4. Esc clears the highlights; a second Esc lists the files, as today
```

- **While typing,** the file jumps to the first match at or below the top line when you pressed `/`. `Esc` while
  typing puts it back there. `Enter` with no match says `not found: osc 52 · Esc, then / finds files`.
- **From the list,** with nothing open, `/osc 52` finds files, as before. `Enter` on `docs/cli.md` opens it at the
  first match, highlighted, with `n` to go on.
- **`/agent` from the list** opens `docs/plans/2026-11-17-agent-plan-pane.md`: a match by name comes first. It
  opens without highlights, since it matched by its path, not its text.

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
                                          │   5b. draw_open: lines, highlights, selection            │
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

- **Chosen after 0.4.14: in the docs pane, `/` with a file open searches only that file,** as in `less`, and the
  box of files goes. Going to another file needs `Esc` first.
- **Built in 0.4.14, then dropped: `/` with a file open finds files, in a box over the open file.** The open file
  came right after the files whose path or title matched, and before other files' matches in the text. It looked
  right in the tests, whose words ("clipboard", "osc 52") match no path, but ordinary words do: "scroll" matches
  11 of this repository's 192 paths ([finding](../findings/2026-12-12-docs-pane-words-match-paths.md)). And a file
  whose own path or title had the word opened without highlights.
- **A second key for finding in the open file,** such as `?` or `Ctrl+f`. In copy mode `?` is backward search
  and `Ctrl+f` is page down, and the docs pane would have two search keys to tell apart.
- **The open file always first in the box.** Then `/readme` `Enter` from an open file that mentions readme
  would stay there instead of opening `README.md`, and there would be two ways to read one key.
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
5. **After 0.4.14, the docs pane's `/` with a file open** (`crates/tos/src/docsview.rs`): typing, `Enter`,
   `Esc` and `Backspace` as in the finder's preview, the title line while typing, stopping following; remove the
   box over the open file (`draw_box`, the open file's place among the matches). Update the unit tests, the
   end-to-end tests, `docs/cli.md` and `README.md`.
6. **Checks:** `cargo fmt -p tos -p finder-core`, `cargo clippy --no-deps -p tos -p finder-core --all-targets -- -D
   warnings`, `cargo test --workspace`.
