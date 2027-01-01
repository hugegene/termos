# Plan: a marketing video for Facebook Reels and YouTube Shorts

**Status:** the second version (41.1 s, now `dist/termos-reel-v2.mp4`) was **posted 2026-12-22**
([the links](#posted-2026-12-22)). A **third version** (`dist/termos-reel.mp4`, 53.9 s), with more of the
finder's navigation, and a **second video** about `tos chief` (`dist/termos-chief-reel.mp4`) were made on
2026-12-27 and **posted the same day** ([the links](#posted-2026-12-27))
([below](#changed-2026-12-27-more-of-the-finders-navigation-and-a-second-video-for-tos-chief)) ·
**Date:** 2026-12-21 · **Changed:** 2026-12-21, the user's decisions
([below](#changed-2026-12-21-the-users-decisions)), then what building it changed
([below](#changed-2026-12-21-what-building-it-changed)); 2026-12-22, HTML and the other agents; 2026-12-27, the
finder's navigation and the second video · **Asked by:**
the user ("help me make a video for facbook reel and youtube short") · **Findings:**
[recording and filming the video](../findings/2026-12-21-reel-recording.md),
[HTML and the other agents](../findings/2026-12-22-reel-html-and-agents.md),
[the finder's navigation and the `tos chief` video](../findings/2026-12-27-reel-navigation-and-chief-video.md) ·
**Builds on:** [the demo animation](2026-11-13-finder-demo-gif.md), [get termos found and used](2026-11-13-marketing.md)

## Decision

**One marketing video of 41.1 seconds, 1080×1920 pixels, with a synthetic voice-over, posted to the Jieeo
Facebook Page and the Jieeo YouTube channel.** (The first version, without HTML and the other agents, was 33.5
seconds; it's kept as `dist/termos-reel-v1.mp4`.)

**Since 2026-12-27 there are two videos,** each with one message
([why two](#changed-2026-12-27-more-of-the-finders-navigation-and-a-second-video-for-tos-chief)):

| Video | Its message | Length | Posted |
|---|---|---|---|
| `dist/termos-reel.mp4`, the third version of this one | Claude Code in `tos`, with the docs pane beside it and the finder, and how you move around in the finder | 53.9 s | no; the version posted on 2026-12-22 is kept as `dist/termos-reel-v2.mp4` |
| `dist/termos-chief-reel.mp4` ([its plan](2026-12-27-chief-reel.md)) | `tos chief` hands your pull requests and your tasks to Claude Code, each in a tab of its own | 47.1 s | no |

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

## Posted on X 2027-01-01

The user's words: "post the tos finder video and the tos chief diagram video to X too". This video is at
https://x.com/Jieeo00/status/2138853336543801784, on Jieeo's account, @Jieeo00.

- **How:** with the skill `x:post` (`--account jieeo`), a dry run first. The other video of the two is in
  [its own plan](2026-12-28-diagram-reel.md#posted-on-x-2027-01-01).
- **The words** are in `dist/termos-reel_x.txt`: shorter than on Facebook, because X allows 280 characters. They keep
  the site's address, because the video says the links are in the caption. X charges about $0.20 for a post
  with a link, and $0.015 for one without (its price list of 2026-12-26).
- X's "made with AI" declaration was left off, as YouTube's was.
- **Not checked:** how the post looks on X, and the sound.

## Posted 2026-12-27

The user's words: "post both videos to facebook and youtube with attractive marketing captions". Both videos
went to the Jieeo Facebook Page (`--page jieeo`) and the Jieeo YouTube channel (`--channel jieeo`), with the
skills `facebook:post` and `youtube:post`, a dry run first.

| Video | Title on both | Facebook Reel | YouTube Short |
|---|---|---|---|
| `dist/termos-reel.mp4`, 53.9 s: Claude Code, the docs pane, the finder | "Claude Code writes a plan. termos opens it right beside it." | https://www.facebook.com/reel/2323571561892045 | https://www.youtube.com/shorts/ywo8SPe5G3o (also https://www.youtube.com/watch?v=ywo8SPe5G3o) |
| `dist/termos-chief-reel.mp4`, 47.1 s: `tos chief` | "Hand Claude Code your tasks and pull requests: tos chief" | https://www.facebook.com/reel/2209258729959623 | https://www.youtube.com/shorts/DG4FdkNvbkk (also https://www.youtube.com/watch?v=DG4FdkNvbkk) |

- All four are public. YouTube took both as Shorts, in the category Science & Technology (28).
- **The words** were written again for these posts, to open with what the viewer gains. They are in `dist/`
  beside each video: `termos-reel_caption.txt` and `termos-chief-reel_caption.txt` for Facebook,
  `termos-reel_youtube.txt` and `termos-chief-reel_youtube.txt` for YouTube. Facebook's first lines are
  "Stop switching windows to read what Claude Code just wrote. In termos, its plan opens right beside it, in
  your terminal." and "A list of tasks and pull requests waiting for you? tos chief hands each one to Claude
  Code, in a tab of its own." Each has the site's and the repository's addresses in its next lines, what the
  video shows as a short list, and six hashtags on Facebook, five on YouTube.
- YouTube's tags: "claude code, codex, antigravity, opencode, terminal, tmux, file manager, open source, rust"
  for the first video; "claude code, ai agents, code review, pull requests, github, terminal, open source" for
  the second.
- YouTube's "synthetic media" declaration was left off, as on 2026-12-22 and for the same reason.
- The version posted on 2026-12-22 is still up: these are new posts, not replacements.
- **Not checked:** how the posts look on Facebook and YouTube, and the sound. Claude can't hear the videos.

## Posted 2026-12-22

The user was sent the second version, asked for the two captions, and then said "ok post".

| Where | Link |
|---|---|
| Facebook Reel, on the Jieeo Page | https://www.facebook.com/reel/1869209627745881 |
| YouTube Short, on the Jieeo channel | https://www.youtube.com/shorts/RdSkcB_llbs (also https://www.youtube.com/watch?v=RdSkcB_llbs) |

Both are public. The title on both is "termos: a terminal workspace for Claude Code"; the words, as described
[below](#example-the-video-scene-by-scene), are now kept as `dist/termos-reel-v2_caption.txt` and
`dist/termos-reel-v2_youtube.txt`.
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

## Changed 2026-12-27: more of the finder's navigation, and a second video for `tos chief`

The user's words: "can you update termos-reel.mp4 to show more of the navgation function of tos finder. Add in
or create another video to demostrate the ability of tos-chief. Suggest 1 or 2 video based on marketing
strategy."

### One video or two: two

```
 one video (not chosen)                     two videos (chosen)
┌───────────────────────────────────┐     ┌───────────────────────────────┐  ┌───────────────────────────────┐
│ Claude Code + the docs pane +     │     │ dist/termos-reel.mp4          │  │ dist/termos-chief-reel.mp4    │
│ the finder + tos chief            │     │ Claude Code, the docs pane    │  │ tos chief: Claude tabs for    │
│ about 93 seconds, two messages    │     │ and the finder: 53.9 s        │  │ pull requests and issues:     │
└───────────────────────────────────┘     │ "a companion for Claude Code" │  │ 47.1 s                        │
                                          └───────────────────────────────┘  └───────────────────────────────┘
```

| Reason | Where it comes from |
|---|---|
| **One message for each video.** The marketing leads with "a companion for Claude Code with a finder and a docs pane". `tos chief` answers another need, handing work to Claude without starting each session, and the README has treated it as a feature of its own since 2026-12-27 | [The marketing plan](2026-11-13-marketing.md#changed-2026-12-14-lead-with-claude-codes-companion), [the `tos chief` demo's plan](2026-12-27-chief-demo-gif.md) |
| **Length.** With the finder's longer part this video is 53.9 s. The `tos chief` scenes, without their end card, are 39.1 s: one video would run about 93 s. Two stay under a minute each | Measured: [finding](../findings/2026-12-27-reel-navigation-and-chief-video.md). That short videos keep their viewers better under a minute is an **estimate** from general knowledge |
| **Two posts, two ways to be found.** Each video gets its own title, first sentence and hashtags: this one for people looking for a terminal for Claude Code, the other for people who want Claude to review pull requests and work through a list of tasks | An **estimate**: neither site's search was measured |
| **Two places to show them.** The README and the site each show two demos, the companion's and `tos chief`'s. One video for each replaces them one for one | `README.md:17` and `:79`, `site/index.html` |

### What changes in this video

| Before (the posted version) | Now |
|---|---|
| Claude writes `plan.md` in the sample folder | Claude writes `plans/online-orders.md`, as in the README's demos: the finder then has a folder to step into, and what is in it is the plan the viewer just saw |
| One finder scene of 10.7 s: `/plan` finds the plan, then five kinds of preview go by | Three finder scenes, 23.5 s together: into a folder and out; down the files with each one previewed; a filter by name, a word found in a preview and a PDF's pages turned |
| The voice lists kinds of file: "Markdown, HTML, PDF pages, pictures, even video" | The voice says what you press and what happens. The kinds of file are named as the selection passes them |
| The camera goes into the preview for most of the scene | The camera shows the whole finder while the selection moves, so the list and the preview are seen together, and goes into the preview for the picture, the found word and the PDF's pages |
| A stretch of Claude's work that shows your login name stays in | Such stretches are left out of every shot, as in the README's demos (see "The login name" below) |

**What the finder's keys do,** read from `crates/tos/src/server/finder/mod.rs` before writing the scenes:

| Where | Key | What it does | Line |
|---|---|---|---|
| The list | `↓` `↑` (or `j` `k`) | moves the selection; the preview follows | `:1335` |
| The list | `→` (or `l`, `Enter`) | goes into a folder; on a file, moves to the preview | `:1345` |
| The list | `←` (or `h`, `Backspace`) | goes up to the folder above | `:1353` |
| The list | `/` | filters by name as you type; `Enter` keeps the filter, `Esc` clears it | `:1362`, `:1267` |
| The preview | `/` | finds a word as you type, highlighting each match; `n` and `N` go to the next and previous | `:1298`, `:1325` |
| The preview of a PDF | `t` | shows the pages as images; `]` and `[` turn them | `:1292`, `:737` |

**The three finder scenes** (the scenes before and after them keep their words; the whole video is in the
table under "Example" as it was posted, and in `story()` in `scripts/demo/reel.py` as it is now):

| Scene | Starts | The voice says | What shows | Caption |
|---|---|---|---|---|
| 5 | 17.5 s | "Open the built-in finder with one command. Step into a folder, there's the plan, and step back out." | A new tab's shell: `tos finder` typed, as large as `tos claude` in scene 2, and held for a second. `Return`: the finder, on `plans/`, the folder Claude made, and the camera moves out to the whole terminal. `→` as the voice says "step into": the list shows `online-orders.md` and the preview the plan, rendered. `←` as it says "step back out" | "`tos finder`: `→` into a folder, `←` back out" |
| 6 | 24.1 s | "Arrow down: a web page, a video, a Word file, a spreadsheet, a PDF, a picture. Each one previewed as you pass." | `↓` eight times, each kind selected as the voice names it: `index.html` as text, the video's frame, `notes.docx`, `overheads.xlsx` as a table, `README.md` (passed quickly), `report.pdf`'s text, `sales.csv` (passed quickly), the picture. The camera then moves in to the picture | "`↓` moves down: each file previewed as you pass" |
| 7 | 32.2 s | "Type a slash to filter by name. Step into a preview to find a word, or turn a PDF's pages. All without leaving your terminal." | `/pdf` typed: the list is down to `report.pdf`. `→` moves to the preview and the camera follows; `/croissant` highlights the word, twice; `t` shows the first page as an image, with its chart; `]` turns to the second page; the camera moves back out | "`/` filters by name · in a preview, find a word or turn pages" |

**Changed 2026-12-27, later the same day: the finder is opened with its command.** The user watched the third
version and asked: "can show the tos finder command in termos-reel.mp4 too". Until then the tour opened the
finder with `Ctrl+t` `f`. Now it opens a new tab (`Ctrl+t` `n`, a shell in the same folder) and types
`tos finder` there, as scene 2 types `tos claude`; the finder tab opens within half a second
([finding](../findings/2026-12-27-reel-finder-command-and-chief-issues-first.md)). Scene 5 becomes: "Open the
built-in finder with one command. Step into a folder, there's the plan, and step back out.", with the caption
"`tos finder`: `→` into a folder, `←` back out". The camera is on the command, as large as `tos claude` in
scene 2, and moves out to the whole terminal as the finder opens. The finder is there a frame or two after
`Return`, so the shot of the command ends just before the key and holds its last frame: the finished command
stays for 1.2 s. The sentence is 1.1 s longer than the one it replaces, and so is the video: 53.9 s.

Every key press falls on the words that name it, because each shot starts at the moment the tour pressed the
key (`to_folder`, `to_html`, …) and lasts as long as the voice gives it. The previews are shown at the speed
they were recorded: each was on screen within 0.25 s of its key, except the video's frame, which took 0.9 s
and is shown at twice the speed ([finding](../findings/2026-12-27-reel-navigation-and-chief-video.md)).

### The login name

Claude Code sometimes lists files with their owner while it works, which puts your login name on the screen:
it did in three of four takes of the README's demo
([finding](../findings/2026-12-27-finder-demo-recording.md)). This video asks Claude for the same plan now, so
it does what `record.py` does:

```
┌ the tour ──────────────┐ 1 every screen it reads:   ┌ take.json ───────────────┐ 3 each shot, without  ┌ film() ─┐
│ wait_for_claude() and  │──time, and whether your───▶│ "private": the stretches │──those stretches─────▶│ the     │
│ the other screen reads │  login name was on it      │ when the name was there  │                       │ video   │
└────────────────────────┘ 2 private_stretches()      └──────────────────────────┘                       └─────────┘
```

A shot that would show nothing else stops the script, and the take is recorded again. The script reads only
the pane that has the focus, so the frames are still looked at before posting.

**What the first take taught (2026-12-27):** the first take's video showed the login name for about 1.5 s, in
the scene "Its plan opens beside it": Claude had run `ls -laR`, and a line of its output names each file's
owner. The take said the name never showed. The cause: between sending the prompt and the plan file's
appearing, the tour waited for the file and did not read the screen, and that is when the listing was there.
`claude_tour()` now reads the screen about once a second during that wait too. The second take found the name
from 13.0 to 24.7 s of the recording and the video leaves that stretch out: the scene goes from Claude starting
to work to Claude writing the plan. Both takes were then searched frame by frame for the picture of the name
([finding](../findings/2026-12-27-reel-navigation-and-chief-video.md), "The takes").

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
and the end card are drawn by Chrome from `scripts/demo/reel.html`, in the site's colours. Since 2026-12-28
their look is in `scripts/demo/reel.css`, which the page of
[the diagram video](2026-12-28-diagram-reel.md) uses too; both videos came out the same after the move. How much each app covers is an **estimate** from general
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

9. ~~*2026-12-27:* more of the finder's navigation.~~ **Done:** the tour is in two parts, `claude_tour()` and
   `finder_tour()`; three finder scenes; a new take, kept in `dist/termos-reel-take/` (the posted version's is
   now `dist/termos-reel-take-v2/`). Later the same day, at the user's request, the finder is opened by typing
   `tos finder` in a new tab, and the take was recorded again. `dist/termos-reel.mp4` is 53.9 s. Findings:
   [the first take](../findings/2026-12-27-reel-navigation-and-chief-video.md),
   [the take with the command](../findings/2026-12-27-reel-finder-command-and-chief-issues-first.md).
10. ~~*2026-12-27:* the second video, about `tos chief`.~~ **Done:** [its plan](2026-12-27-chief-reel.md).
11. ~~*(user)* Watch both with sound. *(with the user's go-ahead)* Post them.~~ **Posted 2026-12-27,** on the
    user's "post both videos to facebook and youtube with attractive marketing captions":
    [the links](#posted-2026-12-27).

**To change the video without recording again:** `python3 scripts/demo/reel.py --take dist/termos-reel-take`
reuses the recording kept there (`--take <folder>` records into a folder that has none yet). The words are in `story()`; a changed sentence is
read again by Kokoro, and the scene's length follows it.
