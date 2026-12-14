# Finding: the short demo GIF as a companion for Claude Code

**Date:** 2026-12-14 · **Plan:** [the demo](../plans/2026-11-13-finder-demo-gif.md), section "The short GIF: a
companion for Claude Code"

## Question

The user asked for the short GIF at the top of the README to focus on `tos` as a companion for Claude Code, with
a finder and a docs pane, and to show no video and no spreadsheet. Three things decided whether the change in
`record.py` and `make_files.py` does that:
- Does any frame of the short GIF show the video, the spreadsheet or the CSV grid, for example at a cut between
  two highlights?
- How long is it, and how much of it is Claude and the docs pane?
- Does the copy from the docs pane still select the plan's title and first step, now that the docs pane's title
  line names the file while following?

## Method

Dev machine: Ubuntu 24.04.5 LTS on x86_64, Ghostty 1.3.1, ffmpeg 6.1.1, Claude Code 2.1.346, `tos` 0.4.15
(release build of `8b3ad71` plus this change).

```bash
python3 scripts/demo/record.py --video ~/ghibli-video/output/full_v5_depth8/babyplayful_ghibli.mp4 \
    --image ~/ghibli-video/output/t2v/flying_baby.mp4 --keep
```

Then:
- **Length and size:** `stat -c %s` and `ffprobe -show_entries format=duration` on each file.
- **What each part shows:** one frame every 1.65 s of `demo-short.gif`, tiled 4×5 and looked at in order.
- **The cuts:** every frame at 15 a second (`ffmpeg -vf fps=15`, 493 frames). A script counted, per frame, the
  pixels that are strongly coloured (the video frame, the picture, the PDF's chart), and printed each change
  between text and colour. The 15 frames on each side of the two cuts inside the finder (the edited
  `index.html` to the PDF, the PDF to the picture) were tiled and looked at one by one.
- **The full tour:** one frame every 2.6 s from 60 s on, tiled, to check the new file order.

## Results

**The files:**

```
demo-short.gif     680 902 bytes, 32.9 s, 832x618
finder-demo.gif  1 292 557 bytes, 111.8 s
finder-demo.webp 1 375 142 bytes, 112 s
recorded 119 s; Claude worked 17.3-30.8 s (13.5 s): 2x in the full GIF, 7x in the short one
whole run: 3 min 8 s
```

**The short GIF, in order** (times read from the frames, 1.65 s apart, so about ±1 s):

| From | What shows |
|---|---|
| 0 s | the finder tab, `index.html` selected, shown as formatted text |
| 1.6 s | a new tab; `tos claude`; Claude Code starts |
| 3.3 s | the prompt typed |
| 5 s | Claude writes `plan.md`; the docs pane opens on the right with it, rendered; title `/plan.md · 1 of 2 · following · Esc lists` |
| 6.6 s | "Done: the plan shows beside Claude, rendered" |
| 9.9 s | `V` `j` `y` in the docs pane; the title line says `copied 234 characters` |
| 13 s | back in Claude; `Ctrl+Shift+v` shows `[Pasted text #1 +8 lines]`, then the plan's title and step 1 |
| 18 s | `Ctrl+t` `Tab` to the finder (on `index.html`); `/plan` |
| 20 s | `plan.md` rendered in the finder |
| 23 s | `index.html`; Neovim inside the preview; the preview shows "Rye loaf" |
| 28.7 s | `report.pdf`: "rendering page 1…" for a few frames, then the page as an image |
| 30.9 s | the picture, to the end at 32.9 s |

**The cuts:** strongly coloured frames start at 28.67 s (frame 431, the PDF's chart) and run to the end; every
frame before is text. The tiles show `index.html` with "Rye loaf", then the PDF, then the picture. No frame
shows the video, the spreadsheet or the CSV grid. Their names stay visible in the finder's file list.

**The copy:** 9 lines were pasted (`+8 lines`): the title, wrapped over 2 rows, a blank line and step 1's 6 rows.
That's the title through the end of step 1, as intended.

**The full tour:** `index.html` edited, the video, `notes.docx`, `overheads.xlsx` (sheet 1, then `]` sheet 2
"Suppliers"), past `plan.md`, `README.md` with a box ticked, the PDF's text, the page as an image and page 2,
`sales.csv` edited in the grid, then the picture.

## Conclusions

- **The short GIF is about Claude Code's companion.** About 20 of its 33 s are Claude, the docs pane and the
  finder finding the plan. The rest is the finder editing a web page, a PDF page and the picture.
- **No video, spreadsheet or CSV grid shows,** including at the cuts. Starting each finder highlight after its `↓`
  keeps the file before it out.
- **Renaming the spreadsheet `overheads.xlsx` works:** the finder opens on `index.html`, in both GIFs.
- **It's 10 s shorter and 0.2 MB smaller** than the 2026-11-21 short GIF (44 s, 0.9 MB).
- **The copy and paste still takes about 8 s,** even at 1.5×–2×: it has two pastes, because Claude folds the first.
  It's the docs pane's main interaction, so it stays.
- **Unknown:** how the new GIF looks on GitHub's README page and on the Pages site. Check after pushing.
