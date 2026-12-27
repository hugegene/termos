# Plan: a demo animation for the README

**Status:** recorded once more (2026-12-27, the second request of the day), not committed · **Date:** 2026-11-13 · **Changed** (2026-11-13, 2026-11-21,
2026-12-14, 2026-12-27 and 2026-12-28, at the user's request):
- **2026-12-28:** the short GIF, `docs/images/demo-short.gif`, is no longer at the top of the README or on the
  site: [the companion video](2026-12-21-reel-and-short.md) is there, by its address on YouTube
  ([plan](2026-12-28-videos-on-readme-and-site.md)). `record.py` still makes the short GIF, because the
  link-preview picture is made from a frame of it. The full tour is unchanged.
- **2026-12-27, later:** the word is found and the lines are copied in the docs pane beside Claude, not in
  the finder; the finder then goes into the folder to show the plan, and back out. The captions are about one
  and a half times bigger. See "The copy is made in the docs pane, and the captions are bigger" below.
- **2026-12-27:** the plan goes in a folder, `plans/`, and the finder walks into it. A word is found in the
  plan's preview, a few lines are selected from there and pasted into Claude. Then the finder goes back out of
  the folder and shows the other previews. Nothing is edited any more, because
  [the finder only shows files](2026-12-27-finder-view-only.md). See
  "The plan in a folder, found and copied in the finder" below, which replaces the tables under "Decision" and
  "The short GIF" where they differ.
- it starts with `tos attach` from a plain shell, and ends with Claude Code in a new tab
- it's recorded in Ghostty instead of xterm, so pictures are in full colour
- it's an animated WebP instead of a GIF: lossless, because a GIF's 256 colours undid Ghostty's full-colour
  pictures. The file name keeps "gif" so links to this plan still work.
- the video and picture steps show the user's Ghibli-style video and a generated picture from `~/ghibli-video`,
  and each recording writes both a WebP and a GIF
- the README shows the GIF, by the user's choice; the WebP stays beside it
- the same recording also gives a 28 s highlights GIF, `docs/images/demo-short.gif`, for the top of the README;
  the full tour folds away below it ([README plan](2026-11-13-readme-marketing.md))
- the order is now: `tos attach`, a finder tab, Claude Code in a new tab writing `server.py`, back to the
  finder where `/server` finds it, then the walk through every file (the user's request). Recorded at 99 s (WebP
  1.5 MB, GIF 1.2 MB) and 33 s for the short GIF (0.8 MB); Claude's 12 s plays at 2× and 6×
- **2026-11-21:** Claude writes a plan instead of a server, to show the docs pane. It's started as `tos claude`
  and asked for `plan.md`; the docs pane opens with the plan on the right of its tab. `Ctrl+p` `→` focuses the
  pane, `V` `j` `y` copy the plan's first lines, `Ctrl+p` `←` and `Ctrl+Shift+v` twice paste them into Claude's
  prompt (not sent). Back in the finder, `/plan` finds `plan.md`, rendered. See "Example: the Claude step" below.
  Recorded at 111 s (WebP 1.4 MB, GIF 1.3 MB) and 44 s for the short GIF (0.9 MB); Claude's 10.5 s plays at 2×
  ([finding](../findings/2026-11-21-demo-docs-pane.md)).
- **2026-12-14:** the short GIF at the top of the README shows one thing: `tos` as **a companion for Claude Code,
  with a finder and a docs pane** (the user's words). It leaves out the video and the spreadsheet (the user's
  request), and also the CSV grid, which looks like a spreadsheet, and the Word file, to keep it short. The full
  tour keeps every file. The sample spreadsheet is renamed `overheads.xlsx`, so it sorts after `notes.docx`:
  the finder now opens on `index.html`, and no spreadsheet shows when the short GIF is in the finder. See
  "The short GIF: a companion for Claude Code" below. Recorded at 33 s for the short GIF (0.7 MB) and 112 s for
  the full tour (GIF 1.3 MB, WebP 1.4 MB); Claude's 13.5 s plays at 7× and 2×
  ([finding](../findings/2026-12-14-demo-short-companion.md)).

**Findings:**
[recording the finder demo GIF](../findings/2026-11-13-demo-gif-recording.md),
[Claude Code in the demo](../findings/2026-11-13-claude-in-demo.md),
[recording in Ghostty](../findings/2026-11-13-ghostty-demo.md),
[WebP instead of GIF](../findings/2026-11-13-demo-webp.md),
[the Ghibli video and picture](../findings/2026-11-13-demo-ghibli-media.md),
[the docs pane in the demo](../findings/2026-11-21-demo-docs-pane.md),
[the short GIF as a companion for Claude Code](../findings/2026-12-14-demo-short-companion.md),
[`tb`'s finder images in xterm](../findings/2026-11-05-xterm-sixel.md)

## Decision

**A script records the demo, so it can be recorded again when the finder changes.** `scripts/demo/record.py` runs
Ghostty on a virtual display and types `tos attach` into its shell. It presses the keys with `xdotool`, records with
ffmpeg and adds a caption bar. Each recording writes a GIF, `docs/images/finder-demo.gif`, which the README shows before
**Install**, and a lossless animated WebP beside it, `finder-demo.webp`.

```
 ┌ Xvfb :N (virtual display, nothing on your screen) ──────────────┐
 │  Ghostty (kitty images), own D-Bus; 104×34 cells, ~836×582 px   │
 │   └ bash ── tos attach ──── tos server, session "main"          │
 │   tabs: finder · 1 bakery (bash) · 2 bakery (claude)            │
 │   HOME, sockets, state and Claude's config in /tmp/tosdemo.*    │
 └─────────────────────────────────────────────────────────────────┘
      ▲ 1 key presses (xdotool)   │ 2 frames, 15 a second (ffmpeg x11grab)
      │  ▲ 3 tos dump-screen:     ▼
      │  │   is Claude done?
 ┌────┴──┴──────────┐  4 captions,     ┌──────────────────────────────────────┐
 │ record.py script ├─────────────────▶│ ffmpeg: caption bar, speed up        │
 │ (the tour)       │  fast-forwards   │ Claude's work, 15 frames a second,   │
 └──────────────────┘  and their times │ lossless ──▶ the WebP                │
                                       └──────────────────────────────────────┘
```

**What it shows** (about 93 s, 832×618 or 836×622 px; WebP about 1.4 MB, GIF about 1.1 MB):

| Step | What happens |
|---|---|
| shell | `tos attach` typed in a plain shell starts session "main"; `tos finder` opens a finder tab, on `index.html` |
| new tab | `Ctrl+t` `n`; `tos claude`; a prompt for a short plan in `plan.md`; Claude's work, sped up (the caption says how much); the docs pane opens with the plan |
| docs pane | `Ctrl+p` `→` `Esc` focuses it; `V`, `j`…, `y` copy the plan's first lines; `Ctrl+p` `←` `Esc`, then `Ctrl+Shift+v` twice, paste them into Claude's prompt |
| back | `Ctrl+t` `Tab` `Esc` to the finder; `/plan` finds `plan.md`, rendered; `Esc` clears the filter |
| `index.html` | the HTML as formatted text; `→` `Enter` opens Neovim, a line is added, `Ctrl+s` `Ctrl+e`, and the preview shows it |
| `movie.mp4` | the length, size and a frame: the user's Ghibli-style video (made up: `mandelbrot.mp4`) |
| `notes.docx` | the Word file as Markdown |
| `overheads.xlsx` | the table; `→` then `]` shows the second sheet (named `budget.xlsx`, and first, until 2026-12-14) |
| `README.md` | rendered; `→` `Enter`, a box is ticked, `Ctrl+s` `Ctrl+e` |
| `report.pdf` | the text; `t` shows the page as an image, `]` the next page, `t` back |
| `sales.csv` | the table; `→` `Enter` opens the grid, `e` changes a cell, `Ctrl+s` saves, `Ctrl+e` closes |
| `snapshot.png` | the picture, in full colour (the kitty protocol): a generated frame of a baby in a cape (made up: `sunset.png`) |

- **The sample files are made up** (`scripts/demo/make_files.py`): a bakery's folder.
  - **The video and the picture:** `--video` and `--image` give them. The README's recording uses
    `~/ghibli-video/output/full_v5_depth8/babyplayful_ghibli.mp4` and a frame of `output/t2v/flying_baby.mp4`
    ([finding](../findings/2026-11-13-demo-ghibli-media.md)).
  - **Without them,** the script draws a sunset and makes a Mandelbrot video, so no real files appear.
- **Claude's part varies from run to run.** Its code and reply differ, and so does how long it takes. The WebP in
  the repo is one run.

## The copy is made in the docs pane, and the captions are bigger (2026-12-27, later)

**Asked for by you,** after seeing the recording below: "the first gif, can do the search for keywords and copy
text from the doc pane, then navigate the finder to find the plan, then navigate out to find the rest. make the
captions bigger for the first and 2nd gif".

**Decision:** the story keeps its parts and changes their order. One recording still gives the short GIF and
the full tour, so both change.

```
 tab "2 bakery"                                               finder tab
 ┌ claude ───────────────────┬ docs pane ─────────────────┐   ┌ file list ─────┬ preview ─────────────┐
 │ ❯ Write a short plan in   │ ▾ plans/online-orders.md   │   │ ▸ plans    (5) │ online-orders.md     │
 │   plans/online-orders.md  │ 1. …                       │   │   index.html   │ the plan, rendered   │
 │ ⏺ Write(plans/…) ───(1)──▶│ 3. Set up [ordering]… (2)  │   │   …        (6) │                      │
 │ ❯ 3. Set up ordering… ◀(4)│    v j j y            (3)  │   └────────────────┴──────────────────────┘
 └───────────────────────────┴────────────────────────────┘
 (1) Claude writes plans/online-orders.md; the docs pane opens with it, beside Claude
 (2) Ctrl+p → Esc focuses the docs pane; / and a word of the plan find it; Enter keeps the match
 (3) v selects the found line, j adds the rest of that step, y copies
 (4) Ctrl+p ← Esc goes back to Claude; Ctrl+Shift+v pastes the lines into its prompt (not sent)
 (5) Ctrl+t Tab goes to the finder; ↑ selects plans, → goes into it, and the plan is previewed, rendered
 (6) ← goes back out of the folder; ↓ walks down the files: web page, spreadsheet, PDF, picture
```

| Scene | What happens | Short GIF | Full tour |
|---|---|---|---|
| shell | `tos attach`; `tos finder` opens a finder tab, on `index.html` | yes | yes |
| Claude | `Ctrl+t` `n`; `tos claude`; the prompt; Claude writes `plans/online-orders.md`, sped up; the docs pane opens with it | yes | yes |
| find, in the docs pane | `Ctrl+p` `→` `Esc` focuses the docs pane; `/` and a word; `Enter` keeps the match | yes | yes |
| select and copy | `v` selects the found line, `j` adds the rest of the step, `y` copies | yes | yes |
| paste | `Ctrl+p` `←` `Esc` goes back to Claude; `Ctrl+Shift+v` pastes into its prompt | yes | yes |
| the plan in the finder | `Ctrl+t` `Tab` to the finder; `↑` selects `plans`; `→` goes in, and the plan shows rendered | yes | yes |
| out of the folder | `←` goes back up to the bakery folder | yes | yes |
| the other files | as in the table of the section below, from `index.html` on | as below | as below |

**What changes in the script:**

- **`word_to_find`** reads the docs pane's text instead of the finder preview's. The pane is about 38 columns
  wide, so a step wraps over more lines there; the copy takes up to 8 lines instead of 4, so that it is still
  the whole step.
- **The finder's part is shorter:** it no longer focuses the preview, finds or copies; it goes in and out.
- **`--no-claude`** has no docs pane, so it leaves out the find, the copy and the paste, as it left out the
  paste before.
- **The finder's own find and copy (`/`, `v`, `y` in its preview)** are no longer in the animations. They work
  as before, and the README describes them.

**Bigger captions** ([finding](../findings/2026-12-27-caption-size.md)):

| | Until now | Now |
|---|---|---|
| Words | 15 px | 22 px |
| Keys (in a box) | 14 px | 20 px |
| Bar, one line of caption | 40 px | 52 px |
| Bar, two lines (when a caption of that animation needs them) | not possible | 84 px |
| Finder demos' size | 832×618 | 832×630 |

- **A caption that is too wide wraps onto a second line,** and then the bar of that whole animation is two
  lines high, so it never changes height while playing. Every caption of the finder demos is written to fit on
  one line. Those of the `tos chief` demo need two.
- **Which animations:** you said "the first and 2nd gif". In the README those are the short GIF and the full
  tour, which come from this recording. On the site the second is the `tos chief` demo. `chief.py` draws its
  captions with this script's code, so all three get the bigger captions and no page mixes two sizes; the
  `tos chief` demo is recorded again for it
  ([its plan](2026-12-27-chief-demo-gif.md)).

**As recorded** ([finding](../findings/2026-12-27-docs-pane-copy-recording.md)), in one take:

| | Short GIF (`demo-short.gif`) | Full tour (`finder-demo.gif`) |
|---|---|---|
| Shown | 34 s, 108 frames | 94 s, 285 frames (106 s recorded) |
| Size | 832×630, 0.8 MB | 832×630, 1.2 MB (`finder-demo.webp`: 1.3 MB) |
| Claude's writing | 18 s, shown 9 times faster | shown 3 times faster |

- **The word found** in that take was "Choose", in the plan's second step. `v` and seven `j`s selected the
  step's eight lines in the docs pane, and `y` copied them ("copied 262 characters").
- **The paste** was folded by Claude Code into "[Pasted text #1 +7 lines]"; the second `Ctrl+Shift+v` unfolded
  it, and the caption says so.
- **Your login name** did not show in this take, so nothing was left out.
- **The link-preview picture** (`docs/images/social-preview.png`) is rendered again, from frame 105 of the new
  short GIF.

**Steps** (all done):
1. `record.py`: captions at the new sizes, wrapping, and the bar's height from the captions; `make_animation`
   returns that height. `chief.py` prints it.
2. `record.py`: `claude()` finds, copies and pastes in Claude's tab; the finder goes into the folder and out.
3. Try it with `--no-claude`; record with Claude Code and your media; look at the frames.
4. Record the `tos chief` demo again; look at the frames.
5. `scripts/social-preview/render.py` again (the frame's number changes); the site's `height` attributes; the
   README's and the site's descriptions.

## The plan in a folder, found and copied in the finder (2026-12-27)

**Replaced in part, later the same day,** by the section above: the copy moved to the docs pane and the
captions grew. The rest (the plan in a folder, the word picked from the screen, no editing, the login-name cut,
the previews and their order) stands.

**Decision:** one recording still gives the short GIF at the top of the README and the full tour. Both now tell
this story, which you asked for:

```
 tab "2 bakery"                                        finder tab
 ┌ claude ──────────────────┬ docs pane ───────────┐   ┌ file list ──────┬ preview ───────────────────┐
 │ ❯ Write a short plan in  │ ▾ online-orders.md   │   │ ▸ plans      (2)│ # Plan: orders online      │
 │   plans/online-orders.md │ # Plan: orders online│   │   index.html    │ 1. …                       │
 │ ⏺ Write(plans/…) ──(1)──▶│ 1. …                 │   │   …             │ 3. Build the [checkout] (3)│
 │ ❯ 3. Build the … ◀──(5)──┼──────────────────────┼───┼─────────────────┤    v j j y            (4)  │
 └──────────────────────────┴──────────────────────┘   └─────────────────┴────────────────────────────┘
 (1) Claude writes plans/online-orders.md; the docs pane opens with it, beside Claude
 (2) in the finder: ↑ selects the new folder, → goes into it, and the plan is previewed, rendered
 (3) → focuses the preview; / and a word of the plan find it, Enter keeps the match
 (4) v selects the found line, j adds the next ones, y copies them
 (5) Ctrl+t Tab goes to Claude's tab; Ctrl+Shift+v pastes the lines into its prompt (not sent)
```

Then `Ctrl+t` `Tab` goes back to the finder, `←` `←` leaves the folder, and `↓` walks down the files.

| Scene | What happens | Short GIF | Full tour |
|---|---|---|---|
| shell | `tos attach`; `tos finder` opens a finder tab, on `index.html` | yes | yes |
| Claude | `Ctrl+t` `n`; `tos claude`; the prompt; Claude writes `plans/online-orders.md`, sped up; the docs pane opens with it | yes | yes |
| into the folder | `Ctrl+t` `Tab` to the finder; `↑` selects `plans`, whose preview lists the file; `→` goes in, and the plan shows rendered | yes | yes |
| find | `→` focuses the preview; `/` and a word; `Enter` keeps the match | yes | yes |
| select and copy | `v` selects the found line, `j` adds lines, `y` copies | yes | yes |
| paste | `Ctrl+t` `Tab` to Claude; `Ctrl+Shift+v` pastes into its prompt | yes | yes |
| out of the folder | `Ctrl+t` `Tab` to the finder; `←` `←` goes up to the bakery folder | yes | yes |
| `index.html` | HTML shown as formatted text, the way Markdown is | yes | yes |
| `movie.mp4` | the length, size and a frame | no | yes |
| `notes.docx` | the Word file as Markdown | no | yes |
| `overheads.xlsx` | the table; `→` then `]` shows the second sheet | yes | yes |
| `README.md` | rendered | no | yes |
| `report.pdf` | the text; `t` shows the page as an image, `]` the next page | yes (the page) | yes |
| `sales.csv` | the table; `Enter` opens the grid, `v` selects cells, `y` copies them | no | yes |
| `snapshot.png` | the picture, in full colour | yes | yes |

**What changed from the recording of 2026-12-14, and why:**

- **The plan's file** is `plans/online-orders.md`, not `plan.md`: you asked for the plan in a folder, and for
  the finder to go into it. Claude makes the folder when it writes the file.
- **The copy is made in the finder's preview,** not in the docs pane. The docs pane still opens by itself beside
  Claude, which is its point; the copy-and-paste is shown once, where you asked for it.
- **A word is found first.** The script picks the word from the screen, because Claude words its plan
  differently every run: a word of five letters or more in a numbered step that appears nowhere above its
  line. `/` and that word make that line the current match, and `v` starts there (a small change to `v`, in
  [the finder only shows files](2026-12-27-finder-view-only.md)). A step whose first line has such a word is
  preferred (the third step, else the second, fourth, first or fifth), so the copy starts at the step's number.
  - **Example, from the recording that is in the README:** the third step began `3. Set up ordering and
    payment. Pick a ready-made ordering`, and "ordering" was nowhere in the title or the first two steps. The
    script typed `/ordering` (match 1 of 2), then `v` `j` `j` `j` `y`, which copied the four lines of the third
    step, and Claude's prompt showed them after the paste.
  - **Example of another step being used, from the take before:** the third step began `3. Add ordering to the
    shop's web page.`, and every long word of that line was already in the first two steps. The second step
    began `2. Choose an order form.`, and "choose" was new, so the script typed `/choose` and copied the second
    step.
  - **Changed during recording (2026-12-27):** the first version took any line of the third step. In one take
    it found "button" on that step's second line, and the copy started in the middle of a sentence.
- **No editing:** the scenes that edited `index.html` in Neovim, ticked a box in `README.md` and changed a cell
  of `sales.csv` are gone. The CSV grid is shown selecting and copying cells.
- **The spreadsheet is back in the short GIF,** at your request ("pdf preview, image and html, .xlsx preview").
  On 2026-12-14 you had asked for it to be left out.
- **The order of the previews is the file list's:** `index.html`, `overheads.xlsx`, `report.pdf`, the picture.
  You named them as PDF, image, HTML, spreadsheet; walking down the list keeps the selection moving one way.
- **"The HTML preview in Markdown mode"** is read as: the HTML file shown the way the finder shows it, as
  formatted text, and not as source in an editor (which is what the old recording did next).

**Your login name stays out of the animations.** In the first take with Claude Code, Claude listed the folder
with `ls -laR`, and the owner of each file, which is your login name, stayed on the screen until the plan was
written. The script now reads the screen while it waits for Claude (it already did, to see when Claude
stops), and:

```
 Claude's pane, read every 1.5 s          record.py                           the animations
 ┌───────────────────────────────┐  (1)  ┌───────────────────────────────┐   ┌─────────────────────────┐
 │ ⏺ Bash(ls -la)                │──────▶│ shows_private(screen)?        │   │ full tour, short GIF,   │
 │   drwxrwxr-x 2 <login> <login>│ text  │  yes: the stretch from the    │(2)│ WebP: cut from the      │
 │ ⏺ Write(plans/online-…)       │       │  last clean look to the next  │──▶│ recording without the   │
 └───────────────────────────────┘       │  clean one goes to `hidden`   │   │ `hidden` stretches      │
                                         └───────────────────────────────┘   └─────────────────────────┘
 (1) `tos dump-screen`, the focused pane's text, compared with your login name and your account's full name
 (2) `without(cuts, hidden)` when the animations are made
```

- **If the name is still on the screen when Claude stops,** the scenes after it would show it too, and cutting
  cannot help. Nothing is cut, and the script ends with a warning that says when the name showed.
- **The same warning** covers every other time the script reads a screen (waiting for Claude's prompt, the
  paste).
- **A look every 1.5 seconds can miss a name that shows for less.** At the 3× of the full tour that would be
  under half a second of animation.
- **Asking Claude not to show it was tried and dropped:** a `CLAUDE.md` in the recording's Claude config folder
  did not reach `claude -p` in three tries ([finding](../findings/2026-12-27-finder-demo-recording.md)), and a
  request would not be a guarantee anyway.
- **`reel.py` records the same way but makes its own cuts,** so it does not use `hidden`. `demo.private_at`
  (the times a screen showed the name) is there for it.

**`--no-claude`** now writes `plans/online-orders.md` itself, with a fixed text, so the whole finder part can be
tried without Claude Code. It leaves out Claude's tab and the paste.

**`reel.py`** (the marketing video's script) is not changed: it has a tour of its own, and
`record.CLAUDE_PROMPT` and `record.lines_to_first_step`, which it uses, stay as they are.

**Steps (all done on 2026-12-27):**
1. Build `tos` in release mode with the finder's editing removed.
2. `record.py`: the new `claude()` and `tour()` (with `copy_from_the_plan()` between them), the word picked
   from the screen, `--no-claude` writing the plan, and the login-name cut.
3. `make_files.py`: only a comment (it said the demo edits `index.html` in Neovim).
4. Try it with `--no-claude`, then record with Claude Code and your media; look at the frames. Four takes were
   needed; [the finding](../findings/2026-12-27-finder-demo-recording.md) says what each one showed.
5. Run `scripts/social-preview/render.py` again, as it uses a frame of the short GIF: now frame 98.
6. Update the README's and the site's descriptions of both GIFs.

**Result:** `demo-short.gif` runs 35 seconds (0.8 MB, 100 frames) and `finder-demo.gif` 93 seconds (1.3 MB;
the WebP is 1.4 MB), all 832×618.

**Left for you:** GitHub's own link preview of the repository is uploaded by hand (Settings → General → Social
preview), from `docs/images/social-preview.png`. The picture in it is the same as before, so it only matters if
you want the file list in it to show `plans/`.

## The short GIF: a companion for Claude Code (2026-12-14)

*Replaced on 2026-12-27 by the section above; kept as the record of that recording.*

**Decision:** the short GIF, `docs/images/demo-short.gif`, shows the agent's loop and nothing else: Claude writes
a file, the docs pane shows it beside Claude, you hand part of it back, and the finder finds it and previews and
edits the rest of the project. It's cut from the same recording as the full tour, as before. Only which pieces
the tour marks as highlights changes, plus their speeds.

```
 short GIF, 33 s (measured)
 0 s      1.6 s                  9.9 s             18 s            23 s                        33 s
 │finder  │ Ctrl+t n, tos claude, │ docs pane:       │ Ctrl+t Tab,   │ index.html edited in Neovim, │ loop
 │on index│ the prompt; Claude    │ V j y copies,    │ /plan finds   │ a PDF page as an image,      │
 │.html   │ writes plan.md, which │ Ctrl+Shift+v     │ plan.md,      │ the picture                  │
 │        │ opens in the docs pane│ pastes to Claude │ rendered      │                              │
```

| In the short GIF | Out of it (still in the full tour) |
|---|---|
| the finder, `tos claude`, the docs pane opening by itself, copying from it and pasting into Claude, `/plan` in the finder, `index.html` edited in Neovim, the PDF page, the picture | the video, the spreadsheet, the CSV grid, the Word file, the `README.md` box ticked |

**Example: what a visitor sees, second by second** (measured on 2026-12-14, about ±1 s;
[finding](../findings/2026-12-14-demo-short-companion.md)):
1. **0–1.6 s:** a finder tab on the bakery folder, `index.html` selected and shown as formatted text.
2. **1.6–9.9 s:** `Ctrl+t` `n`, `tos claude`, and the prompt, sped up. Claude works (13.5 s, shown at 7×), and
   `plan.md` opens on its own in the docs pane on the right, rendered. "Done" stays for 2.6 s.
3. **9.9–18 s:** `V` `j` `y` in the docs pane copy the plan's title and first step (`copied 234 characters`);
   `Ctrl+Shift+v` twice pastes them into Claude's prompt. At 1.5× to 2× it takes 8.4 s, down from 10.0 s (measured from when each caption starts).
4. **18–23 s:** `Ctrl+t` `Tab` to the finder; `/plan` finds `plan.md`, rendered.
5. **23–33 s:** `index.html` edited in Neovim inside the preview, a PDF page as an image (from 28.7 s), then the
   picture (from 30.9 s).

**Why rename the spreadsheet:** the finder opens on the first file, and the list was `budget.xlsx`,
`index.html`, …, so the short GIF's first frame and its return to the finder both showed a spreadsheet.
`overheads.xlsx` sorts after `notes.docx` (case is ignored), so the first file is `index.html`. Its content is
unchanged: the winter budget.

**Options considered:**
- **Start the short GIF in Claude's tab:** the return to the finder would still show the first file, the
  spreadsheet.
- **Press `↓` after `tos finder`:** the full tour would show the spreadsheet first, then jump away without a
  caption.
- **Rename the spreadsheet (chosen):** one name in `make_files.py`, and both GIFs open on `index.html`.

**Steps:**
1. `make_files.py`: write `overheads.xlsx` instead of `budget.xlsx`.
2. `record.py`:
   - the tour starts on `index.html` and walks `index.html`, the video, `notes.docx`, `overheads.xlsx`,
     `README.md`, `report.pdf`, `sales.csv` and the picture;
   - only the HTML edit, the PDF page and the picture are marked for the short GIF, each starting after its
     `↓`, so no frame of the file before it shows;
   - the docs pane's copy, the paste and the return to the finder are marked at 1.5× to 2×;
   - `lines_to_first_step` skips the docs pane's title line, which now names the file
     (`/plan.md · 1 of 2 · following · Esc lists`).
3. Build `tos` 0.4.15 in release mode and record again with the user's media; measure the short GIF in a new
   finding.
4. Update the README's and the Pages site's description of the GIF, and the marketing plan.

## Example: the Claude step, key by key

Changed on 2026-11-21: Claude writes `plan.md` instead of `server.py`, and the docs pane shows it.

```
 tab "2 bakery"                                   ┌ finder tab ─────────────┐
 ┌ claude (60%) ─────────────┬ docs (40%) ───────┐ │ /plan                   │
 │ ❯ Write a short plan in   │ ▾ plan.md         │ │ ▸ plan.md  │ # Plan …   │
 │   plan.md for …           │ # Plan: online …  │ │            │ (rendered) │
 │ ⏺ Write(plan.md)  ──(1)──▶│ 1. Add an order … │ └─────────────────────────┘
 │ ❯ # Plan: online … ◀─(3)──┤ (2) V j j y copies│        ▲ (4) Ctrl+t Tab, /plan
 └───────────────────────────┴───────────────────┘
 (1) the hook: tos hook --agent claude ─▶ add-doc ─▶ the server opens the docs pane
 (2) OSC 52 from the docs pane ─▶ tos ─▶ Ghostty's clipboard
 (3) Ctrl+Shift+v: Ghostty pastes ─▶ tos ─▶ Claude's prompt
```

1. **`Ctrl+t` `n`:** a new tab, "2 bakery", opens with a shell.
2. **`tos claude`, `Enter`:** Claude Code starts with the docs pane's hook. Its config folder is the script's own:
   - a copy of your login
   - the notices you've already seen
   - the sample folder trusted

   So it starts without first-run notices.
3. **The script waits for Claude's prompt.** It polls `tos dump-screen` until `❯` shows.
4. **It types the request and presses `Enter`:**
   `Write a short plan in plan.md for taking the bakery's orders online`.
5. **The script waits for Claude to finish.** Every 1.5 s it reads the screen again. It stops when all three hold:
   - `plan.md` exists
   - "esc to interrupt" is gone
   - the screen is unchanged since the last read

   Meanwhile the hook has opened the docs pane, on the right, with `plan.md` open. Claude's work is sped up to
   show for at most 6 s; the factor is the time taken ÷ 6 s, at least 2.
6. **"Done" shows for a few seconds,** with the plan beside Claude's reply.
7. **`Ctrl+p` `→` `Esc`:** the docs pane has the focus. **`V`** selects the first line on screen, the plan's title;
   **`j`** extends it to the first step, and **`y`** copies: the title line says `copied N characters`.
8. **`Ctrl+p` `←` `Esc`, then `Ctrl+Shift+v` twice:** back in Claude, Ghostty pastes the lines into its prompt.
   Claude folds a paste of several lines into `[Pasted text #1 +5 lines]`, and the second paste shows them. It
   isn't sent. Ghostty runs with `--app-notifications=no-clipboard-copy`, so no toast covers the screen.
9. **`Ctrl+t` `Tab` `Esc`, then `/plan` `Enter`:** in the finder, `plan.md` is highlighted and its preview is
   rendered. `Esc` clears the filter, and the tour starts from the first file. It passes `plan.md` on its way
   from `overheads.xlsx` (until 2026-12-14, `notes.docx`) to `README.md`.

## Options considered

- **Recording tools:**
  - **vhs, or asciinema with agg:** neither is installed. Neither draws sixel or kitty images, so the image,
    video and PDF steps would show only coloured blocks.
  - **The user's own terminal:** it shows real images, but it can't be re-run and it takes over the desktop
    while it records.
  - **The end-to-end test harness** (`crates/tos/tests/e2e.rs`): it reads the screen as text and has no images.
  - **A terminal on Xvfb (chosen):** it runs headless, and it's driven by key presses.
- **Which terminal:**
  - **xterm** (the first version): real images, but sixel, with 216 colours
    ([finding](../findings/2026-11-05-xterm-sixel.md)). Kept as `--terminal xterm`.
  - **Ghostty (chosen, at the user's request):** full-colour pictures through the kitty protocol. It needs its own
    D-Bus and some care ([finding](../findings/2026-11-13-ghostty-demo.md)).
- **How Claude Code signs in:**
  - **Your real `~/.claude`:** your settings, plugins and hooks would show, and the session would land in your
    history.
  - **An API key:** there isn't one on this machine.
  - **A copy of your login in a config folder of its own (chosen):**
    - it leaves out the keys that say who you are
    - it's deleted afterwards, also with `--keep`
    - it refuses to run if the token has less than 30 minutes left, so the copy never refreshes it and can't
      sign out the original
- **Waiting for Claude:**
  - **A fixed time:** Claude's time varies.
  - **Watching the screen (chosen):** shown sped up, so the demo stays short.
- **Format:**
  - **GIF** (the first versions): plays everywhere, but its 256 colours band the pictures. Kept as `.gif`.
  - **gifski:** better GIF palettes, but it isn't installed or packaged here, and its files are bigger
    (an **estimate**).
  - **Lossy WebP:** at quality 90 it's barely smaller than lossless.
  - **Lossless animated WebP (chosen, by the user):** every pixel exact, and about 1.4 MB
    ([finding](../findings/2026-11-13-demo-webp.md)). Whether GitHub plays it in a README isn't checked yet.
  - **Both (the user's request):** one recording writes the WebP and the GIF. The README shows the GIF, the
    user's choice: it plays in every viewer, though its pictures are a little posterised.
- **The picture:**
  - **The baby-walker PNGs in `~/ghibli-video`:** they look like a third party's product photo, so they may not
    be free to publish.
  - **A frame of the generated `flying_baby.mp4` (chosen):** made by the user's own pipeline, from text only.

## Steps

1. Sample files: `scripts/demo/make_files.py`.
2. The recorder: `scripts/demo/record.py`.
   - **Its own folder:** HOME, `TOS_SOCKET_DIR`, `TOS_STATE_DIR` and `CLAUDE_CONFIG_DIR` are under a short
     `/tmp/tosdemo.*`, and `TOS_NO_UPDATE_CHECK=1` and `DISABLE_AUTOUPDATER=1` are set. The environment is built
     from scratch, so `ZELLIJ` or `TMUX` from the caller can't turn images off.
   - **The terminal:** Ghostty with its theme Catppuccin Mocha, size 10 and 104×34 cells. It runs under
     `dbus-run-session`, with `--gtk-single-instance=false` and `--config-default-files=false`, and with gvfs and
     accessibility off (`GIO_USE_VFS=local`, `GTK_A11Y=none`). Its shell is bash, so the tour begins by typing
     `tos attach`.
     - **`--terminal xterm` instead:** `-ti vt340`, 256 colour registers, `metaSendsEscape`, and the same colours.
   - **Keys:** sent through XTEST, to the focused window. xterm ignores events sent to a window.
   - **Claude's config:**
     - your `~/.claude.json` without its per-user keys
     - `hasCompletedOnboarding`
     - the sample folder trusted
     - `autoModeEnvSetup.dismissed`, so no dialog follows the task ([finding](../findings/2026-11-13-claude-in-demo.md))
   - **The animation:**
     - captions drawn with Pillow, with keys as small boxes
     - Claude's work cut out and sped up with `trim`, `setpts` and `concat`, then back to 15 frames a second
     - **WebP (the default):** `libwebp_anim`, lossless, at a steady 15 frames a second. libwebp merges
       repeated frames into longer ones, so the last frame keeps its time
       ([finding](../findings/2026-11-13-demo-webp.md)).
     - **GIF (`--out` ending in `.gif`):**
       - `mpdecimate` with `max=15`, so the last frame keeps its time ([finding](../findings/2026-11-13-demo-gif-recording.md))
       - **one palette,** made from frames the tour marks, plus the captions: the finder, the video (counted
         twice), the PDF page, the picture (three times), Claude's reply and the code
       - bayer dithering at scale 4, so the pictures band less and the background stays solid
         ([finding](../findings/2026-11-13-ghostty-demo.md))
       - `-fps_mode vfr`
   - **Clean-up:**
     - It ends the session, the terminal and Xvfb.
     - It ends every process that has the demo's `TOS_SOCKET_DIR` in its environment, or works in the folder:
       Ghostty's D-Bus services, or a server Claude started.
     - It unmounts anything under the folder, then deletes it.
   - **`--no-claude`:** stops after the finder.
3. Record to `docs/images/finder-demo.gif` and `.webp`, and show the GIF in the README.

**To record again** after a finder change: `cargo build --release`, then

```bash
python3 scripts/demo/record.py --video ~/ghibli-video/output/full_v5_depth8/babyplayful_ghibli.mp4 \
    --image ~/ghibli-video/output/t2v/flying_baby.mp4
```

Without `--video` and `--image`, it shows the made-up video and picture. If a step changes keys, edit `tour()` or
`claude()` in `record.py`. The finder's waits are fixed times, so a slow machine may need longer ones.
