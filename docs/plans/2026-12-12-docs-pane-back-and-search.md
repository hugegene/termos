# The docs pane: `Backspace` undoes stray keys, and `/` finds files by title and text

**Status:** built (2026-12-12): the user answered "ok build" to all of it · **Date:** 2026-12-12 ·
**Related:** [the docs pane](2026-11-17-agent-plan-pane.md), [its `/` filter](2026-11-23-docs-pane-filter.md),
[following filters](2026-11-27-docs-pane-follow-filter.md) · **Finding:**
[what the docs pane lists here, and what `/` finds](../findings/2026-12-12-docs-pane-contents.md)

**Changes:**
- **2026-12-12, after 0.4.14, the box over the open file is gone.** With a file open, `/` now finds a word in that
  file, as in the finder's preview. It no longer finds files in a box over it; for that, `Esc` back to the list,
  then `/`. Stray keys after `/` still leave the open file on screen, and `Esc` puts it back as it was. See
  [finding a word](2026-12-12-find-in-preview-and-docs.md), first entry under Changes. The text below still
  describes the box, as built then.
- **2026-12-12, while building,** a few details differ from the proposal below, which has been updated to match:
  - **By folder,** the top folder's own files (`README.md`, `CLAUDE.md`) are listed after the folders, as in a
    file manager, rather than folded under a "(top folder)" line.
  - **`x` says how to undo it** in the title line: `dropped 2026-12-12-x.md · ⌫ brings it back`.
  - **The title while typing** counts as before, adding the matches in the text:
    `/clipboard▏ · 0 of 189 · 18 in the text · Enter opens · Esc cancels`.
  - **The line under a match in the text** loses its Markdown: no `**`, `` ` `` or list marks.
  - **Searching the text of this repository's 189 files took 3 ms,** once, in a release build (the
    [finding](../findings/2026-12-12-docs-pane-contents.md), "After building").

## Summary

The user wrote on 2026-12-12: "the doc plane is not ideal now, 1) in filter mode, accidental typing filter away
the current viewing doc. 2) its hard to find a document with when the filter is unknown. 3)does it every md file
in all folders? does it show other kind of file? suggest what can be improved".

Proposed, most useful first:

| Change | Answers |
|---|---|
| **`Backspace` goes back** to what the pane showed before: the file, the filter, the scroll. It also brings back a file that `x` dropped. | stray keys |
| **Typing after `/` keeps the open file on screen.** The matches show in a box over its top lines. `Enter` with no match does nothing. | stray keys |
| **A letter the pane doesn't use is flagged** in the title line: `"i" isn't a key here · ⌫ back · Ctrl+t ← leaves`. | stray keys |
| **`/` also matches each file's title, and its text.** The box has two parts: names and titles, then matches in the text with the line that matches. | finding a file |
| **`t` lists by folder:** one folded header per folder, with its count, so you can browse without knowing a name. | finding a file |
| **Still Markdown only.** Here, every other document-like file is test data, a recorded screen or the web site. | other file types |

## What the pane lists today

**Every Markdown file of the git repository the pane starts in,** from the repository's top folder, even when the
pane starts in a subfolder:

- the files git tracks, plus new files that `.gitignore` doesn't ignore;
- `.md` and `.markdown` only; nothing else, not even `.txt`;
- never files in agents' own folders, such as `~/.claude`;
- not ignored files (`target/`), and not the files inside a git submodule or a nested repository;
- **outside a repository:** the folder and three levels of subfolders, skipping hidden folders, `node_modules`
  and `target`, at most 1,000 files.

The agent's hook also reports only `.md` and `.markdown` files inside the agent's working folder.

**In this repository** that is 187 files, 919 KB. 86 of them (46%) are generated command pages under `docs/cli/`.
The 27 other document-like files (`.txt`, `.pdf`, `.html`, `.docx`, `.xlsx`) are test files in
`crates/finder-core/tests/data/`, recorded screens in `docs/findings/data/` and the site's `index.html`.

## How a stray key loses the open file today

**Two facts from the code:**
- **A mouse press in a pane gives it the keyboard focus.** That includes clicking a line to copy it
  (`fn mouse` in `crates/tos/src/server/mod.rs`). The wheel scrolls without moving the focus.
- **In the docs pane, most letters act at once,** and nothing can be undone:
  - `q` closes the pane;
  - `e` opens the file in an editor in a new pane;
  - `x` drops the highlighted file from the list;
  - `f` follows;
  - `/` starts a filter and closes the open file;
  - `Enter` opens or closes;
  - `j`, `k`, `g`, `G` and space scroll;
  - `v` and `y` select and copy.

**Walking through it.** Claude has written `docs/plans/2026-12-12-x.md`, and the pane shows it alone. The title
reads `/2026-12-12-x.md · 1 of 188 · following · Esc clears`. You click a line to copy it: the docs pane now has
the focus. Then you type your reply, `fix docs/plans`, and press `Enter`:

```
 key      what the docs pane does                                       what shows
 ───────  ────────────────────────────────────────────────────────────  ──────────────────────────────────
 f        follows: opens Claude's newest file alone (the same plan)     the plan
 i        nothing                                                        the plan
 x        drops the highlighted file, the plan; its filter goes with it  all 187 other headers, none open
 space    moves the highlight a page down                                the list
 d o c s  nothing                                                        the list
 /        starts a filter                                                /▏ · 187 of 187
 plans    the filter is "plans"                                          the 40 or so paths that match
 Enter    opens the best match and keeps the filter                      the newest other plan, /plans
```

The plan you were reading is gone. `Esc` clears `plans` but doesn't bring it back, and `/` can't find it, because
a dropped file stays out of the list until the agent writes it again. The only ways back are to wait for that, or
to close the pane with `q` and open it again with `Ctrl+t d`.

The keys travel as any keys do. The focus decides which pane gets them:

```
 ┌──────────┐ 1. click on a line  ┌────────────┐ 2. mouse press  ┌────────────┐ 3. focus = docs pane
 │ terminal │ ──────────────────▶ │ tos attach │ ──────────────▶ │ tos server │ ─────────────────────┐
 │          │ 4. "fix docs/plans" │  (client)  │ 5. keys         │            │ 6. keys on the pty   ▼
 │          │ ──────────────────▶ │            │ ──────────────▶ │            │ ──────▶ ┌──────────────────┐
 └──────────┘                     └────────────┘   (socket)      └────────────┘         │ tos docs --list  │
                                                                                        │ f, x, /, Enter … │
                                       (the agent's pane, claude, gets nothing) ✗       └──────────────────┘
```

## The proposal

### `Backspace` goes back

- **The pane remembers each thing it showed:** the open file, the filter or following's single file, whether it
  was following, and the file's scroll position. It keeps the last 50; that number is an **estimate**.
- **A new step is remembered** each time the open file or the filter changes, from any cause:
  - `Enter` or `Tab`, or a click on a header;
  - `/` then `Enter`, or `Esc` clearing a filter;
  - `f`, or `x`;
  - following opening the agent's next file.
- **`Backspace` goes back one step.** Going back stops following, so the agent's next write doesn't move you
  again. Going back past an `x` puts the dropped file back in the list.
- **The same key as the finder's preview,** where `Backspace` goes back after following a link.

In the walk-through above, two presses of `Backspace` bring the plan back:
- the first goes back from the `plans` filter to the list with nothing open;
- the second goes back past the `x`, to the plan, alone.

### Typing after `/` keeps the open file on screen

- **While you type, the matches show in a box** under the title line, over the top of the open file. The box
  takes up to a third of the rows, the share the open file leaves today (`BODY_SHARE`).
- **The file underneath changes only on `Enter`.** `Esc` closes the box and nothing else has changed.
- **`Enter` with no match does nothing:** the box stays and says `(no match) · Esc cancels`. Today it leaves a
  kept filter that shows nothing.
- **With nothing open,** the matches use the whole pane, as today.

### A letter the pane doesn't use is flagged

- **These letters do nothing today:** `a b c d h i l m n o p r s u w z` (and `t` until the folder view uses it).
- **Typing one shows a note in the title line** until the next key: `"i" isn't a key here · ⌫ back · Ctrl+t ←
  leaves`.
- **Why it helps:** a sentence typed into the wrong pane hits one of these within a word or two, so you notice
  after a word rather than after the `Enter`.

### `/` also matches titles and text

- **A file's title** is its first `# ` heading. The lister reads it when it lists the files, and keeps it until
  the file changes.
- **The box has two parts:**
  - **Names and titles:** the path has the typed letters in order, as today, or the title has the typed words.
    Best match first.
  - **In the text:** the file's text has every typed word, in any order, case ignored. Each match shows the first
    line that has them, and the newest file comes first.
- **`Enter` on a match in the text** opens that file, scrolled to that line.
- **The search runs on a thread of its own,** as the lister does, so a large repository never holds up the keys.
  All the Markdown here is 919 KB ([the finding](../findings/2026-12-12-docs-pane-contents.md)).

**Walking through it:**
- **You type `/selecting`.** Today nothing matches. With titles, `docs/plans/2026-11-21-preview-select-copy.md`
  shows under names and titles: its title is "Selecting and copying text in the finder's preview".
- **You type `/clipboard`.** Today nothing matches, since no path has those letters in order. With text search,
  16 files show under "in the text", each with its line:

```
┌─ docs pane, 60 columns ──────────────────────────────────────┐
│ /clipboard▏ · 0 of 187 · 16 in the text · Enter opens · Esc …│
│ ┌──────────────────────────────────────────────────────────┐ │
│ │ in the text                                              │ │
│ │▸ docs/cli.md                                             │ │
│ │    …copies with OSC 52, which tos passes to your terminal…│ │
│ │▸ docs/plans/2026-11-07-finder-menu.md                    │ │
│ │    …or the absolute path, to the clipboard with OSC 52…  │ │
│ │  … 14 more                                               │ │
│ └──────────────────────────────────────────────────────────┘ │
│   # Plan: the export button      ◀ the open file, unchanged  │
│   **Status:** proposed                                       │
└──────────────────────────────────────────────────────────────┘
```

Inside the docs pane's program, the search sits beside the lister that exists today:

```
 tos docs --list FILE (one program, in the docs pane)
┌────────────────────────────────────────────────────────────────────────────────────────┐
│  lister thread                    main loop                       (new) search thread  │
│  git ls-files, every 20 s         keys, drawing                   files' text, cached  │
│        │ 1. paths and titles  ┌──────────────┐  2. the typed words      ▲              │
│        └─────────────────────▶│ Docs         │ ─────────────────────────┘              │
│                               │              │ ◀──────────────────────── 3. matches:   │
│                               └──────────────┘                           file, line    │
└────────────────────────────────────────────────────────────────────────────────────────┘
```

### `t` lists by folder

- **`t` switches** between the list as today, newest first, and one header per folder, in alphabetical order.
- **Each folder header is folded** and shows its count. `Enter` or a click unfolds it, and its files show in the
  list's order, newest first, by name only. The folder of the open file stays unfolded; folding it closes the
  file.
- **The agent's files written in this tab** stay on top, above the folders, by their whole path.
- **The top folder's own files** come last, after the folders.
- **`Tab` passes over folders' headers.** A filter, or following's single file, shows as a plain list.

```
 docs · 189 · by folder · f follows
▸ docs/plans/2026-12-12-docs-pane-back-and-search.md    now
▸ crates/alacritty_terminal/                              3
▸ docs/                                                   1
▸ docs/cli/                                              24
▸ docs/cli/action/                                       62
▾ docs/findings/                                         55
  ▸ 2026-12-12-docs-pane-contents.md                    now
  ▸ 2026-11-27-…                                         15d
▸ docs/plans/                                            40
▸ scripts/                                                1
▸ README.md                                              1d
▸ CLAUDE.md                                              1d
```

**Generated pages stop crowding:** the 86 under `docs/cli/` become two folded lines.

### Still Markdown only

**No other file types for now.** In this repository every other document-like file is test data, a recorded
screen or the web site, so listing them would add 27 entries of noise. The finder already previews PDFs, images,
Office files and HTML.

## Options considered

- **Ask before `x` drops a file.** `Backspace` undoes it, and a question costs a key every time you mean it.
- **A click in the docs pane's text doesn't move the focus,** so copying leaves the keys with the agent. This
  stops the commonest way stray typing gets in. But no other pane works that way, and it does nothing for focus
  moved with `Ctrl+t →`. Worth trying if `Backspace` and the note aren't enough.
- **Ignore keys that come as fast as typing.** Guesswork: holding `j` down to scroll looks the same.
- **A separate key for searching the text,** such as `?`. You'd have to know which kind of match you need; one
  box with both parts doesn't ask.
- **Letters in order for the text too.** Over 919 KB of text nearly every file would match.
- **Show the title instead of the path on each header.** The pane is 40% of the tab, and paths are already cut
  from the left. Titles show in the box when they match.
- **Leave out generated folders,** with a list of folders to skip in `config.kdl`. The folder view already folds
  them, and one repository's layout doesn't belong in the user's global settings. It can come later if wanted.
- **List only the folder the pane starts in,** not the whole repository. This helps in a very large repository;
  later, if one needs it.

## Steps

All built on 2026-12-12, in `crates/tos/src/docsview.rs` and `crates/tos/src/docsview/search.rs`. Each step works
and is tested on its own.

1. **`Backspace` goes back** (`crates/tos/src/docsview.rs`):
   - a history of what showed, pushed wherever the open file or the filter changes;
   - `x` remembers the dropped file, and going back restores it;
   - unit tests: `fix docs/plans` then `Enter`, then two presses of `Backspace`, brings the plan back alone.
2. **The box while typing after `/`:**
   - draw the matches over the open file's top third;
   - `Enter` with no match does nothing;
   - unit tests: the open file still shows while typing; `Esc` leaves everything as it was.
3. **The note for unused letters,** with a unit test.
4. **Titles and text:**
   - the lister reads titles;
   - the search thread;
   - the box's two parts;
   - `Enter` scrolls to the line;
   - unit tests with `clipboard` and `selecting`;
   - an end-to-end test in `crates/tos/tests/e2e.rs`.
5. **The folder view on `t`,** with unit tests.
6. **`docs/cli.md`:** the new keys, the box, and the folder view.
