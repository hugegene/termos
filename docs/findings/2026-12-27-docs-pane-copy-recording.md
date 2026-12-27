# Finding: recording the demos with the copy in the docs pane and bigger captions

**Date:** 2026-12-27 · **Plans:** [the README's demo animations](../plans/2026-11-13-finder-demo-gif.md),
[the `tos chief` demo](../plans/2026-12-27-chief-demo-gif.md) · **Follows:**
[how big the captions can be](2026-12-27-caption-size.md),
[the recording with the copy in the finder](2026-12-27-finder-demo-recording.md)

## Question

The demos change in two ways: the word is found and the lines are copied in the docs pane beside Claude
instead of in the finder's preview, and the captions are drawn at 22 pixels instead of 15. Before the new
animations replace the ones in `docs/images/`, three things had to be checked, because each decides whether a
take is kept or recorded again:

1. Does the script find a word and copy a whole step in the docs pane, which is about 38 columns wide, with
   whatever plan Claude writes?
2. Do the bigger captions fit, on one line in the finder demos and on two in the `tos chief` demo?
3. Does anything of the user's show, such as the login name that Claude's `ls -l` put on screen in an earlier
   take?

## Method

Machine: Linux 6.8.0-155, Ghostty under Xvfb, ffmpeg, Claude Code 2.1.358. `target/release/tos` as built for
commit `07ab38e`.

```
# 1. the captions, without recording: every caption of both scripts laid out by record.caption_lines at 832 px
python3 (a short script importing record and chief; widths from Pillow, DejaVu Sans 22 / DejaVu Sans Mono Bold 20)

# 2. a trial without Claude
python3 scripts/demo/record.py --no-claude --out <scratch>/trial.gif --short-out <scratch>/trial-short.gif

# 3. the finder demos, with Claude Code and the user's media
python3 scripts/demo/record.py --video <the user's video> --image <the user's picture> \
    --out <scratch>/finder-demo.gif --out <scratch>/finder-demo.webp --short-out <scratch>/demo-short.gif

# 4. the tos chief demo
env -u TOS_SESSION -u TOS_PANE_ID python3 scripts/demo/chief.py --out <scratch>/chief-demo.gif

# 5. frames: one a second of the short GIF, one every 3 seconds of the full tour's second half, one every
#    2 seconds of the tos chief demo, tiled into contact sheets with ffmpeg and looked at
ffmpeg -i demo-short.gif -vf fps=1 frames/f%02d.png

# 6. the link-preview picture
python3 scripts/social-preview/render.py
```

## Results

**Captions, laid out before recording** (804 pixels are free on a line):

| Script | Captions | On two lines | Widest line |
|---|---|---|---|
| `record.py` | 29 | 0 | 727 px |
| `chief.py` | 14 | 4 | 803 px |

**The trial without Claude:** 56 s recorded; full 56 s, 0.6 MB; short 15 s, 0.2 MB; both 832×630.

**The finder demos, one take:**

```
finder-demo.gif: 1.2 MB, 94 s (106 s recorded), 832x630
finder-demo.webp: 1.3 MB, 94 s (106 s recorded), 832x630
demo-short.gif: 0.8 MB, 35 s (106 s recorded), 832x630
  sped up 3x: 17.9-36.0 s
```

- By its frames, `demo-short.gif` has 108 frames and runs 34.3 s; `finder-demo.gif` has 285 and runs 93.5 s.
- The short GIF's caption for Claude's writing says "sped up 9×"; the full tour's says 3×.
- The script found "Choose", in the plan's second step, typed `/Choose` in the docs pane (its title line then
  read "/choose · match 1 of 1"), pressed `v` and seven `j`s, and `y` reported "copied 262 characters". The
  selection ran from "2. Choose an ordering service. Compare" to the step's last line, "loss.": eight lines.
- The first `Ctrl+Shift+v` showed "[Pasted text #1 +7 lines]" in Claude's prompt; the second unfolded it into
  the eight lines.
- No "left out" line and no warning: the login name was never on a screen the script read.
- Frames: every scene in the planned order; every caption on one line. Three frames of the short GIF are
  shorter than 90 ms after the 20th second (frames 99, 102 and 107); each shows the scene it belongs to
  (`index.html`, `report.pdf` while its page renders, `snapshot.png`), not a stray one.

**The `tos chief` demo, one take:**

```
chief-demo.gif: 1.0 MB, 67 s (72 s recorded), 832x662
  sped up 2x: 50.4-60.3 s
```

- 328 frames, 66.8 s. The caption bar is 84 pixels high; captions on one line sit in its middle.
- Claude's review found the same bug (`discount // 100`) and waited; the issue file was
  `todo/2026-12-27-1525-widgets-export-csv-empty.md`; the issue's Claude worked for 12 seconds.
- No warning about the login name. What shows of the account is "Sonnet 5.6 with low effort · Claude Max" and
  "Opus 5.6 · Claude Max"; folders show as `/tmp/tosdemo.…/home/…` or `~/…`; the people are the stand-ins
  `@sam` and `alex`, the repository `acme/widgets`.

**The link-preview picture:** `social-preview.png: 1280×640, frame 105 of demo-short.gif (832×579 after the
caption crop), 231725 bytes`. It shows the finder previewing `snapshot.png`, as before.

## Conclusions

- **All three animations are kept from their first take** and are in `docs/images/`.
- **The docs pane's find and copy work for the demo as they are;** no change to `tos` was needed. Up to eight
  lines are copied there, where the finder's preview needed four for the same step.
- **22-pixel captions fit:** on one line in the finder demos, and on two in the `tos chief` demo, whose GIF is
  44 pixels taller than before (662 instead of 618). The finder demos are 12 pixels taller (630).
- **Still not known:** whether a plan could be worded so that no step has a new word of five letters; the
  script then finds "plan" and copies three lines, which was not seen in any take.
