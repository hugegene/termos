# Plan: a demo animation for the README

**Status:** done · **Date:** 2026-11-13 · **Changed** (2026-11-13, 2026-11-21 and 2026-12-14, at the user's request):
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

## The short GIF: a companion for Claude Code (2026-12-14)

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
