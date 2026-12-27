# Finding: recording the finder demo's new story

**Date:** 2026-12-27 · **Plan:** [a demo animation for the README](../plans/2026-11-13-finder-demo-gif.md), its
section "The plan in a folder, found and copied in the finder" · **Earlier finding of the same day:**
[where the finder edits files, and what the demo's new scenes need](2026-12-27-finder-editing-and-demo.md), which
left three things unknown until recorded.

## Question

1. **How long do the two animations run** with the new story? The README and the site state the lengths.
2. **Which word does the recording search for,** and does the copy that follows read well? The script has to
   pick the word from Claude's plan, which is worded differently every run.
3. **Does anything of the user's show on the screen?** The animations are public.
4. **Can the recording ask Claude not to show the login name,** with a `CLAUDE.md` in the Claude config folder
   the recording makes? The choice between asking Claude and cutting the animation depends on it.

## Method

Machine: the user's Linux desktop (Ubuntu, kernel 6.8), Ghostty on Xvfb, `tos` built from this tree with
`cargo build --release --offline`, Claude Code 2.1.358 signed in with a copy of the user's login.

```
# a trial without Claude Code: the script writes the plan itself
python3 scripts/demo/record.py --no-claude --out <scratch>/trial.gif --short-out <scratch>/trial-short.gif

# each take with Claude Code and the user's media, written outside the repository first
python3 scripts/demo/record.py \
    --video ~/ghibli-video/output/full_v5_depth8/babyplayful_ghibli.mp4 \
    --image ~/ghibli-video/output/t2v/flying_baby.mp4 \
    --out <scratch>/finder-demo.gif --out <scratch>/finder-demo.webp --short-out <scratch>/demo-short.gif

# looking at a take: one frame a second, tiled into sheets
ffmpeg -i demo-short.gif -vf fps=1 frames/f%02d.png
ffmpeg -pattern_type glob -i 'frames/f*.png' -vf "scale=640:-1,tile=3x4:padding=6:color=white" sheet%d.png

# how long each frame of the short GIF lasts, around a frame that looked wrong
ffprobe -select_streams v -show_entries frame=pts_time,pkt_duration_time -of csv=p=0 demo-short.gif
```

For question 4, a Claude config folder made by `record.claude_config()` (the function the recording uses), with
`CLAUDE.md` in it saying "The secret word for this session is plover.", and
`claude -p "… What is the secret word for this session? …"` run with `CLAUDE_CONFIG_DIR` set to it: once with
Claude's shell environment, once more with a `CLAUDE.md` in the working folder as well, and once with only the
variables the recording's terminal has (`HOME`, `PATH`, `LANG`, `SHELL`, `CLAUDE_CONFIG_DIR`,
`DISABLE_AUTOUPDATER`).

## Results

**The takes.** "Recorded" is the length of the screen recording; the animations are cut from it.

| Take | Script | Recorded | Full tour | Short GIF | Word found | Lines copied | What was wrong |
|---|---|---|---|---|---|---|---|
| trial | `--no-claude` | 62 s | 62 s, 0.6 MB | 20 s, 0.2 MB | `build` (step 3, first line) | 2 | nothing; no Claude, no paste |
| 1 | first version | 106 s | 94 s, 1.3 MB | 35 s, 1.0 MB | `sourdough` (step 3, first line) | 4 | the login name showed while Claude worked |
| 2 | with the login-name cut | 105 s | 89 s, 1.3 MB | 33 s, 0.9 MB | `button` (step 3, second line) | 3 | the copy started in the middle of a sentence |
| 3 | word on a step's first line preferred | 103 s | 92 s, 1.4 MB | 34 s, 0.9 MB | `choose` (step 2, first line) | 3 | one stray frame |
| 4 | the next key kept clear of the web page's cut | 107 s | 93 s, 1.3 MB | 35 s, 0.8 MB | `ordering` (step 3, first line) | 4 | nothing: this take is in `docs/images/` |

All are 832×618 pixels. The WebP of each take was within 0.1 MB of its full-tour GIF.

**Take 1, the login name.** Claude's first command was `ls -laR . | head -60; find . …`, and its output stayed
on the screen until the plan was written:

```
● Bash(ls -laR . | head -60; find . -type f -size -20k \( -name '*.md' -o … \) | head -20 | xargs …)
  ⎿ .:
    total 3540
    drwxrwxr-x 2 <login> <login>    4096 Dec 27 14:36 .
    … +45 lines (ctrl+o to expand)
```

In the full tour, sped up 3×, it was in three of the frames taken one a second.

**Take 2, the cut.** Claude listed the folder the same way. The script printed:

```
  sped up 3x: 17.9-36.0 s
  left out, as the screen showed your login name while Claude worked: 19.2-30.2 s
```

The frames of Claude's scene, two a second, showed the prompt, the spinner, then the written plan; none showed
the listing. In take 3 Claude used `find`, the name never showed, and nothing was cut. In take 4 it listed the
folder with owners again:

```
  sped up 2x: 18.0-36.1 s
  left out, as the screen showed your login name while Claude worked: 19.3-28.7 s
```

and again no frame of Claude's scene, two a second, showed the listing.

**Take 2, the paste.** Three lines pasted into Claude's prompt as text. In take 1, four lines pasted as
`[Pasted text #1 +3 lines]`, and the script's second `Ctrl+Shift+v` unfolded them.

**Take 3, the stray frame.** Frame times of the short GIF around the end of the web page's scene:

```
23.470000,0.260000 23.730000,0.540000 24.270000,1.000000 25.270000,0.060000 25.330000,1.070000
```

The frame at 25.27 s, shown for 0.06 s, was the video selected ("loading frame…"), which the short GIF leaves
out. The mark for the web page's scene lasted 2.2 s, and the next `↓` was pressed 2.2 s after it began. Takes 1
and 2 had the same timing and were not checked for it.

**Take 4, the same check.** With the `↓` pressed 2.7 s after the mark began, the three shortest frames of the
short GIF (0.07 s each, at 28.40, 32.60 and 34.80 s) showed `index.html`, `report.pdf` and `snapshot.png`, each
inside its own scene. The short GIF has 100 frames; frame 98 is the picture.

**Question 4.** All three runs of `claude -p` exited 0 and answered that they did not know the secret word:

```
exit 0 | out: NONE
exit 0 | out: Secret word: UNKNOWN / Project's colour: UNKNOWN
exit 0 | out: 1. Secret word: UNKNOWN / 2. Project's colour: UNKNOWN
```

## Conclusions

- **Lengths:** the short GIF runs 35 seconds and the full tour 93 seconds in the take that was kept. Both
  change by a few seconds from take to take (33 to 35 s, and 89 to 94 s), with how long Claude works, how much of
  its work is left out and how many lines are copied.
- **The word:** taking it from a step's first line makes the copy start at the step's number. When the third
  step's first line has no word that is new, another step's does.
- **The login name can show,** whenever Claude lists files with their owner: it did in three of the four
  takes. The script now leaves those stretches out and warns when it cannot. A look at the frames is still worth
  it before publishing.
- **A cut must end before the next key is pressed,** with room to spare: the recording runs a few frames behind
  the script's clock. The pause after the web page's mark is now 2.7 s.
- **A `CLAUDE.md` in the recording's config folder is not a way to steer Claude here.** It did not reach
  `claude -p`, also not the one in the working folder, so the test says nothing certain about an interactive
  session; why was not looked into, as cutting does not depend on Claude at all.
- **Not checked:** `reel.py`, the marketing video's script, records the same way and makes its own cuts. A take
  of it can show the login name in the same way.
