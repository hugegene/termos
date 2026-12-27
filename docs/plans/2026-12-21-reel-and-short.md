# Plan: a marketing video for Facebook Reels and YouTube Shorts

**Status:** **posted 2026-12-22** ([the links](#posted-2026-12-22)): the second version
(`dist/termos-reel.mp4`, 41.1 s), with the user's two additions of 2026-12-22
([below](#changed-2026-12-22-html-in-the-finder-scene-and-the-other-agents)) · **Date:** 2026-12-21 · **Changed:** 2026-12-21, the user's decisions
([below](#changed-2026-12-21-the-users-decisions)), then what building it changed
([below](#changed-2026-12-21-what-building-it-changed)); 2026-12-22, HTML and the other agents · **Asked by:**
the user ("help me make a video for facbook reel and youtube short") · **Findings:**
[recording and filming the video](../findings/2026-12-21-reel-recording.md),
[HTML and the other agents](../findings/2026-12-22-reel-html-and-agents.md) · **Builds on:**
[the demo animation](2026-11-13-finder-demo-gif.md), [get termos found and used](2026-11-13-marketing.md)

## Decision

**One marketing video of 41.1 seconds, 1080×1920 pixels, with a synthetic voice-over, posted to the Jieeo
Facebook Page and the Jieeo YouTube channel.** (The first version, without HTML and the other agents, was 33.5
seconds; it's kept as `dist/termos-reel-v1.mp4`.)

- **Message:** using Claude Code in `tos`, with the docs pane beside it and the file finder. Near the end, one
  scene says that Codex and Antigravity work the same way and that OpenCode, or any other agent, runs in a tab.
- **Voice:** Kokoro, a text-to-speech program already on this machine, with the voice `af_heart`. The Jieeo
  reels in `~/jieeostocks` use the same voice for their sales script.
- **Recording:** a landscape terminal with large text and real key presses, as the README's demos are recorded.
- **Camera:** each scene shows the pane where things happen, scaled to fill the phone's width.
- **Words on screen:** one short caption per scene, for people watching muted.
- **Links:** the post's caption on both sites gives `https://termos.ji-eeo.com/` and
  `https://github.com/hugegene/termos`. The end card shows both too.
- **Posting:** with the `facebook:post` and `youtube:post` skills, after the user has watched the video.

## Posted 2026-12-22

The user was sent the second version, asked for the two captions, and then said "ok post".

| Where | Link |
|---|---|
| Facebook Reel, on the Jieeo Page | https://www.facebook.com/reel/1869209627745881 |
| YouTube Short, on the Jieeo channel | https://www.youtube.com/shorts/RdSkcB_llbs (also https://www.youtube.com/watch?v=RdSkcB_llbs) |

Both are public. The title on both is "termos: a terminal workspace for Claude Code"; the words are
`dist/termos-reel_caption.txt` and `dist/termos-reel_youtube.txt` as described [below](#example-the-video-scene-by-scene).
YouTube's "synthetic media" declaration was left off: the video is a screen recording with a generic synthetic
voice, not something a viewer could take for a real person or event.

## Changed 2026-12-21: the user's decisions

The user's words: "sound use syntheic voice-over to market and introduce termos. caption should provide the link
to my webpage and github, post to Jieeo facebook and youtube. do it as a marketing vieo. … focus on using claude
with doc plane and with finder."

| Before (proposed) | Now (decided) |
|---|---|
| No sound, captions only | A synthetic voice-over that introduces and markets termos, plus short captions |
| About 28 seconds; the captions set the timing | About 35 seconds; the voice-over sets the timing |
| Which Page and channel: open | The Jieeo Facebook Page and YouTube channel |
| Links only on the end card | Links to the webpage and GitHub in the post's caption, and on the end card |
| A new mode in `scripts/demo/record.py` | A new script, `scripts/demo/reel.py`, that shares the recorder's setup |

## Changed 2026-12-21: what building it changed

| Planned | Built | Why |
|---|---|---|
| The caption under the terminal | The caption **above** the terminal, under the brand row | Both apps draw their own words over the bottom of a video; the top is read first |
| A terminal box about 1260 pixels tall | A window of at most 1020×1100 pixels, with round corners | Leaves the bottom 350 pixels free |
| Font size "about 30", cells "about 24×51" | Font size 30, cells of 24×53: the terminal is 1920×1378 | Measured |
| The opening shows the whole terminal | It shows the whole terminal, then moves in to Claude's pane | The whole terminal is small in a tall frame; 4 seconds of it looked empty |
| The camera slides to the docs pane while Claude works | It waits on Claude's pane until the docs pane appears, then crosses | The docs pane only exists once `plan.md` is written |
| "PDFs" in the voice-over | "PDF pages" | Kokoro says "PDFs" without the "s" |
| The user's picture as it is (832×480) | Scaled to 1200 pixels wide before recording | At its own size it filled only the top of the preview |
| "Install it with one line" on the end card | "Free and open source, for Linux and Mac", and the two links | The install line is too long to read or type from a phone; the site has it |

## Changed 2026-12-22: HTML in the finder scene, and the other agents

The user's words, after watching the first version: "can add html too in finder section, also says its for codex
and antigravity, opencode".

**What `tos` does today,** read from the code before changing the video's words:

| Fact | Where it's from | What it means for the video |
|---|---|---|
| The finder previews an HTML file as text: converted to Markdown, then rendered like Markdown | `crates/finder-core/src/lib.rs:223` and `:282` | The finder scene can show it |
| The sample folder's first file is `index.html`, a bakery's web page | `scripts/demo/make_files.py` | It's selected as soon as the `/plan` filter is cleared: the HTML preview needs no new key presses, only a pause |
| `tos codex` starts OpenAI's Codex with the docs pane's hook | `crates/tos/src/agents.rs:27`, `docs/cli.md` | "Codex works the same way" is what the README already says |
| `tos agy` starts Google's Antigravity command-line program with the hook | `crates/tos/src/agents.rs:29` | The same for Antigravity |
| **There is no `tos opencode`** | `agents.rs` has Claude, Codex, Antigravity, Cursor, Grok and Gemini; [the finding on launch flags](../findings/2026-11-21-agent-launch-flags.md) only notes how OpenCode could be given a hook | The docs pane does not open by itself beside OpenCode. OpenCode runs in a tab like any program, and `Ctrl+t d` opens a docs pane that lists the folder's Markdown files and follows changes (`crates/tos/src/docsview.rs:1709`) |
| Only `tos claude` has been tried against the real program | `docs/cli.md`: "the others follow each agent's documentation" | The video repeats the README's claim for Codex and Antigravity; nobody has run them under `tos` |
| Kokoro reads "Use Codex" as the noun "use" (`jˈuːs`) | `kokoro.tokenizer.phonemize` | The sentence doesn't start with "Use" |

**So the video changes in two places:**

| Before | Now |
|---|---|
| The finder scene shows Markdown, a PDF page, a picture and a video | It shows **HTML** too, second: `index.html` as rendered text. The voice says "Markdown, HTML, PDF pages, pictures, even video" |
| Nothing about other agents | A new scene before the end card: "Codex and Antigravity work the same way. Open Code, or any other agent, runs in a tab." It shows a card with the commands, `tos claude`, `tos codex`, `tos agy` and `opencode`, appearing one by one |
| The posts' words name Claude Code only | They also name Codex, Antigravity and OpenCode, in the text, the hashtags and YouTube's tags |

**Why the voice doesn't just say "works with Codex, Antigravity and OpenCode":** a viewer has just watched the
plan open by itself beside Claude, and would expect the same from `tos opencode`, which doesn't exist. The card
and the sentence say what is true: three agents start with `tos …`, and OpenCode runs in a tab. Adding a
`tos opencode` launcher is possible ([the finding](../findings/2026-11-21-agent-launch-flags.md) says how: an
environment variable that loads a plugin); it's a change to `tos` and a release, so it's the user's call, not
part of this video.

**The recording was made again,** which it needed in any case: the first take was in the session's temporary
folder, which was emptied. The new take is kept in `dist/termos-reel-take/` (42 MB, not in git), so later changes
to the words or the camera don't need another recording. It is the second of two takes: in the first, Claude
Code's own screen showed "1 failed" in red for a moment
([finding](../findings/2026-12-22-reel-html-and-agents.md)).

## What was checked, and what it changes

| Fact | Where it's from | What it means |
|---|---|---|
| The docs pane takes 40% of its tab's width | `crates/tos/src/server/docs_pane.rs:25`, `DOCS_SHARE = 0.4` | In an 80-column terminal Claude gets about 48 columns and the docs pane about 32, not 40 and 40 |
| The finder's list takes 35%; under 60 columns it shows one pane | `crates/tos/src/server/finder/mod.rs:46` and `:49` | At 80 columns the preview is about 52 columns |
| `tos list-panes -j` gives each pane's `x`, `y`, `cols`, `rows` and `kind` | `docs/cli.md` | The camera reads where each pane is; nothing is hard-coded |
| Kokoro (`kokoro_onnx`), Pillow and numpy are installed for `python3` | `python3 -c 'import …'` | No new installs |
| Kokoro's files are in `~/jieeostocks/voices` (`kokoro-v1.0.onnx`, `voices-v1.0.bin`) | `ls` | The script takes that folder as an option |
| Xvfb, Ghostty, xdotool, ffmpeg 6.1.1, LibreOffice, Claude Code and Chrome are installed | `command -v` | The recorder's needs are met |
| `target/release/tos` is 0.4.18, built today | `tos --version` | No rebuild needed |

So the recording is **80 columns × 26 rows at font size 30** (cells of 24×53 pixels, 1920×1378 in all,
[measured](../findings/2026-12-21-reel-recording.md)). The larger text keeps the close-ups sharp: the docs pane's
32 columns are 768 pixels wide, scaled up 1.33 times to the window's 1020.

## Example: the video, scene by scene

The recording is one landscape terminal. The camera is a rectangle that moves over it.

```
 the recording: 80 columns × 26 rows
┌───────────────────────────────────────────────┬───────────────────────────────┐
│ Claude Code (about 48 columns)                │ docs pane (about 32 columns)  │
│ > Write a short plan in plan.md …             │ plan.md                       │
│                                               │ # Taking orders online        │
│ ◀──────── camera: Claude's pane ────────────▶ │ ◀─── camera: docs pane ─────▶ │
└───────────────────────────────────────────────┴───────────────────────────────┘
  ◀──────────────────────── camera: the wide shot ──────────────────────────────▶
```

| Scene | Starts | The voice says | What shows | Caption |
|---|---|---|---|---|
| 1 | 0.0 s | "Meet termos: the terminal workspace built for Claude Code." | The whole terminal, Claude on the left and its plan on the right; then the camera moves in to Claude's pane | "Meet termos: the terminal workspace for Claude Code" |
| 2 | 4.0 s | "Start Claude with one command, and ask it for a plan." | Claude's pane: `tos claude`, then the prompt typed, sped up about 2 times | "Start Claude Code with `tos claude`" |
| 3 | 7.8 s | "The plan opens right beside it, in a docs pane, rendered and easy to read." | Claude works, sped up; the docs pane appears and the camera crosses to it | "Its plan opens beside it, in the docs pane" |
| 4 | 13.1 s | "Select a few lines, and paste them straight back into Claude's prompt." | Lines selected in the docs pane; the camera crosses back as they're pasted | "Copy lines back into the prompt" |
| 5 | 17.5 s | "A built-in finder finds any file and previews it: Markdown, HTML, PDF pages, pictures, even video. All without leaving your terminal." | The finder: `/plan` finds `plan.md`; the camera moves in to the preview; then `index.html` as text, a PDF page, the picture, the video frame, each as the voice names it; then back out | "The finder previews Markdown, HTML, PDFs, pictures, video" |
| 6 | 28.2 s | "Codex and Antigravity work the same way. Open Code, or any other agent, runs in a tab." | A card where the terminal was, its lines appearing as the voice names them: `$ tos claude` Claude Code, `$ tos codex` Codex, `$ tos agy` Antigravity, `$ opencode` OpenCode, "or any other agent, in a tab beside the finder" | "Also for Codex, Antigravity and OpenCode" |
| 7 | 34.6 s | "termos. Free and open source, for Linux and Mac. Find the links in the caption." | End card: the logo, "termos", "The terminal workspace for Claude Code", `termos.ji-eeo.com`, `github.com/hugegene/termos` | none |

Each scene lasts as long as its sentence, with 0.3 s of quiet before it and 0.35 s after: the recording is sped
up to fit, or its last frame is held. The scenes are in `story()` in `scripts/demo/reel.py`. The voice-over
spells OpenCode as "Open Code", which Kokoro reads the same way (`ˈoʊpən kˈoʊd`).

In scene 5 the five kinds go by in 4.6 seconds, because that is how fast the voice lists them: the HTML page
shows for 1.1 s, the PDF page for 1.3 s and the picture for 0.9 s.

**The posts' words** are written, in `dist/` beside the video (not in git):
- `dist/termos-reel_caption.txt`, for Facebook: the pitch in the first line, then "Install it:
  https://termos.ji-eeo.com/" and "The code: https://github.com/hugegene/termos", a paragraph on the docs pane and
  the finder (with HTML), a paragraph on the other agents ("Codex and Antigravity work the same way: start them
  with "tos codex" or "tos agy". OpenCode, or any other agent, runs in a tab with the finder next to it."), and
  eight hashtags, `#codex`, `#antigravity` and `#opencode` among them.
- `dist/termos-reel_youtube.txt`, YouTube's description, with the same two links in its second line and the
  same two paragraphs. The title is still "termos: a terminal workspace for Claude Code"; the tags gain "codex",
  "antigravity" and "opencode". YouTube doesn't make links in a Short's description clickable, so the end card
  shows them too.

## The frame

```
      1080 pixels
┌──────────────────────┐ 0
│ (left empty)         │    the apps' own buttons
│ logo + "termos"      │    the brand row, at 104
│ the caption, 2 lines │    208 to 448, in white and the brand's yellow
├──────────────────────┤ 470
│ the terminal:        │    a window of at most 1020×1100 pixels with round corners; a camera view of another
│ the camera's view    │    shape is centred in this space
├──────────────────────┤ 1570
│ left empty,          │    350 pixels: both apps draw the title, the account's name and buttons here
│ the logo's waves     │
└──────────────────────┘ 1920
```

The background, the brand row, each caption, the agents' card (in the terminal's place, drawn like its window)
and the end card are drawn by Chrome from `scripts/demo/reel.html`, in the site's colours. How much each app covers is an **estimate** from general
knowledge, not measured.

## How it gets made and posted

```
┌ Xvfb (a virtual display) ──────────┐  1 key presses (xdotool)   ┌──────────────────────┐
│ Ghostty, 80×26 cells, large text   │◀───────────────────────────│ scripts/demo/reel.py │
│  └ tos attach ── tos server        │  2 `tos list-panes -j`:    │                      │
│     tabs: claude + docs · finder   │────where each pane is─────▶│                      │
└────────────────┬───────────────────┘                            └───┬──────────────┬───┘
                 │ 3 frames, 30 a second (ffmpeg x11grab)             │              │ 4 one sentence
                 ▼                                                    │              ▼   per scene
              raw.mkv ──5 each scene's frames──▶ Python (Pillow): crop │        Kokoro, voice af_heart
                                                to the camera, scale, │              │ 6 one sound clip
                                                add band and caption ◀┘              ▼   per scene
                                                     │ 7 finished frames         voice.wav
                                                     ▼                               │
                                          ffmpeg: H.264 video + AAC sound ◀──────────┘
                                                     │
                                                     ▼
                                          dist/termos-reel.mp4 (not in git: `/dist` is ignored)
                                                     │ 8 the user watches it and says yes or asks for changes
                                      ┌──────────────┴──────────────┐
                                      ▼                             ▼
                          9 facebook:post skill          9 youtube:post skill
                            (a Reel on Jieeo's Page)       (a Short on Jieeo's channel)
```

- **Shared with the README's recorder:** the virtual display, Ghostty, the key presses, Claude Code with its own
  config folder, the sample files and the clean-up. `scripts/demo/record.py`'s set-up moves into a function both
  scripts call, with the terminal's size, font size and frame rate as arguments.
- **New in `reel.py`:** its own tour with named marks, the voice clips, the camera, the tall frame, the end card
  and the MP4.
- **Frames are composed in Python**, not in one long ffmpeg filter: a camera that eases between rectangles is a
  few lines of Pillow, and each scene's frames come from ffmpeg already at the right speed.

## Options considered

| Option | Why not |
|---|---|
| Fit the README's 33-second GIF into a tall frame | 104 columns in 1080 pixels is 10 pixels a character: unreadable on a phone |
| Record a narrow, tall terminal (54 columns) | Under 60 columns the finder shows one pane, and Claude and the docs pane would share 54 columns |
| Stack Claude's pane above the docs pane | `tos` doesn't look like that: the docs pane is on the right |
| Piper's voice (`en_US-hfc_female-medium`, also installed) | The Jieeo project's own notes say it reads a sales script "at one flat pitch", and it uses Kokoro for that |
| No voice, or the user's own music | The user chose a voice-over |

## Steps

1. ~~Refactor `scripts/demo/record.py`: its set-up becomes a shared function.~~ **Done:** `recording()`, with the
   terminal's size, font size and frame rate as arguments. Checked by recording the README's demos to scratch
   files: the full tour came out at 112 s and 1.4 MB and the short one at 33 s and 0.7 MB, 832×618, as before.
2. ~~A test recording at 80×26 with large text, and a finding.~~ **Done:**
   [finding](../findings/2026-12-21-reel-recording.md).
3. ~~Write `scripts/demo/reel.py`.~~ **Done,** with `scripts/demo/reel.html`.
4. ~~Render `dist/termos-reel.mp4`, look at its frames, adjust, and send it to the user.~~ **Done:** 33.5 s,
   7.4 MB. Both posting skills' dry runs pass: the Page `jieeo` and the channel Jieeo are set up, and YouTube
   will treat it as a Short.
5. ~~*(user)* Watch it, with sound: Claude can check the pictures but can't hear the voice.~~ **Done:** the user
   was sent the second version and said "ok post".
6. ~~*(with the user's go-ahead)* Post it with `facebook:post` and `youtube:post`; write the two links into
   [the marketing plan](2026-11-13-marketing.md).~~ **Done 2026-12-22:** [the links](#posted-2026-12-22).
7. ~~Add `reel.py` to `CLAUDE.md`'s line about `scripts/demo/`.~~ **Done.**

8. ~~*2026-12-22:* HTML in the finder scene and the scene about the other agents.~~ **Done:** a new recording
   (the tour pauses on `index.html`), the card in `reel.html`, and scenes that can show cards in `reel.py`.
   [Finding](../findings/2026-12-22-reel-html-and-agents.md).

**To change the video without recording again:** `python3 scripts/demo/reel.py --take dist/termos-reel-take`
reuses the recording kept there (`--take <folder>` records into a folder that has none yet). The words are in `story()`; a changed sentence is
read again by Kokoro, and the scene's length follows it.
