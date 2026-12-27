# Plan: a marketing video of `tos chief` for Facebook Reels and YouTube Shorts

**Status:** **posted 2026-12-27** ([the links](#posted-2026-12-27)) · **Date:** 2026-12-27 · **Changed:** 2026-12-27, issues first and then the pull
request ([below](#changed-2026-12-27-issues-first-then-the-pull-request)) · **Asked by:** the user ("Add in or
create another video to demostrate the ability of tos-chief. Suggest 1 or 2 video based on marketing
strategy.") · **Findings:** [the first version: voice lengths, trials and takes](../findings/2026-12-27-reel-navigation-and-chief-video.md),
and [the same for the issues-first version](../findings/2026-12-27-reel-finder-command-and-chief-issues-first.md) ·
**Builds on:** [the marketing video](2026-12-21-reel-and-short.md), whose camera, voice and frame it uses, and
[the demo GIF of `tos chief`](2026-12-27-chief-demo-gif.md), in whose made-up world it is filmed

## Decision

**A second video, `dist/termos-chief-reel.mp4`, about `tos chief` only:** 47.1 seconds, 1080×1920 pixels, with
the same synthetic voice, frame and end card as the first video, `dist/termos-reel.mp4`.

- **Why a video of its own, and not a part of the first:** decided in
  [the first video's plan](2026-12-21-reel-and-short.md#changed-2026-12-27-more-of-the-finders-navigation-and-a-second-video-for-tos-chief).
  In short: one message for each video, and both stay under a minute.
- **Message:** `tos chief` hands your pull requests and your tasks to Claude Code, each in a tab of its own, and
  nothing is posted until you say so.
- **The order (changed 2026-12-27):** the issue queue first, then a pull request. `tos chief start`; tasks told
  to Claude become issue files in `~/tos-issues`; the poller picks one up and Claude solves it in a tab;
  closing the tab starts the next issue; then a review is requested on GitHub and Claude reviews the pull
  request.
- **What it films:** the made-up world of `scripts/demo/chief.py` (a stand-in GitHub, a repository
  `acme/widgets`, the real Claude Code), in a tour of its own, which names its moments for the scenes to be cut
  between. `docs/images/chief-demo.gif` keeps `chief.py`'s tour, pull request first.
- **How:** a new script, `scripts/demo/chief_reel.py`, which holds the video's tour and scenes. The world and
  the recording's set-up come from `chief.py`; the voice, the camera, the frame and the encoding come from
  `scripts/demo/reel.py`.
- **Posting:** not part of this plan. The user watches it first, as with the first video.

## The video, scene by scene

The recording is one landscape terminal of 80 columns × 26 rows, as in the first video. The camera has three
views of it:

```
 the recording: 80 columns × 26 rows
┌ tab bar: 1 tos-issues × │ 2 tos-chief × │ 3 * rev-2 × │ 4 iss-… ──────── main ┐
│ the tab's pane, 80 columns wide           ┆                                   │
│ (the poller's log, or Claude Code)        ┆                                   │
│                                           ┆     ┌ docs pane (32 columns) ───┐ │
│ ◀──── camera: the left 56 columns ──────▶ ┆     │ only in the tab where     │ │
│       (text 1.4 times larger)             ┆     │ Claude writes the issue   │ │
│                                           ┆     └───────────────────────────┘ │
└───────────────────────────────────────────────────────────────────────────────┘
  ◀──────────────────────── camera: the whole terminal ─────────────────────────▶
```

| Scene | Starts | The voice says | What shows | Caption |
|---|---|---|---|---|
| 1 | 0.0 s | "Meet tos chief. It hands your tasks and your pull requests to Claude Code, each in a tab of its own." | A later moment first: three tabs, and Claude in an issue's tab, done. The camera moves in to the left | "Meet tos chief: Claude tabs for your issues and pull requests" |
| 2 | 6.7 s | "Start it with one command. Its poller watches one folder for issues." | `tos chief start` typed; the tab `tos-chief` opens, and its log says "issue queue: ~/tos-issues" | "`tos chief start`: its poller watches one folder for issues" |
| 3 | 11.4 s | "Issues for all your repositories go in that folder. Tell Claude your tasks, and it writes them down." | The first tab: `cd tos-issues`, `tos claude`, two tasks for `widgets` typed; Claude writes two issue files, and the camera moves to the docs pane, where one shows with its line `repo: ~/widgets` | "Issues for all your repositories go in that folder" |
| 4 | 18.7 s | "The poller picks one up, and opens a Claude tab to solve it." | The poller's tab: a new line, and the tab `iss-…` in the tab bar; then that tab, where another Claude fixes `report.py`, sped up | "The poller picks one up: Claude solves it in its own tab" |
| 5 | 23.3 s | "Close the tab, and the next issue starts by itself." | `Ctrl+t` `x`; the poller's log says "issue done" and "opened tab iss-…", and the second issue's tab appears; then that tab, where Claude starts on it | "Close the tab: the next issue starts" |
| 6 | 28.3 s | "It watches GitHub too. When your review is requested, Claude reviews the pull request in your clone." | The log's new lines and the tab `rev-2`; then that tab, where Claude reviews, sped up | "It watches GitHub too: Claude reviews the pull request" |
| 7 | 34.8 s | "The review waits for you. Nothing is posted until you say so." | Claude's findings; the camera moves out to the whole terminal, the tab now `* rev-2` | "Nothing is posted until you say so" |
| 8 | 39.1 s | "tos chief comes with termos. Free and open source, for Linux and Mac. Find the links in the caption." | End card: the logo, "termos", "`tos chief`: Claude tabs for your issues and pull requests", "Comes with termos · free and open source", `termos.ji-eeo.com`, `github.com/hugegene/termos` | none |

Each scene lasts as long as its sentence, with 0.3 s of quiet before it and 0.35 s after, as in the first video.
Four last longer: scene 3 by 1 s, so that the issue file can be read (the first film of the first version gave
the docs pane 1.3 s in all, half of it with the camera still moving); scene 4 by 0.6 s, for Claude's work;
scene 5 by 1.4 s, to show the next issue's tab and Claude starting in it; and the end card by 1 s, as in the
first video. 47.1 s in all. The scenes are in
`story()` in `scripts/demo/chief_reel.py`.

**What the voice may say** was checked against `README.md` and `docs/chief.md`: the poller asks GitHub every
minute; Claude starts in your clone and waits before posting or pushing; an issue is a Markdown file that a
Claude started in the issue folder writes; issues for one folder are solved one at a time, and the next starts
when the tab is closed. Kokoro reads "tos chief" as `tˈɑːs tʃˈiːf`, "toss chief".

## Changed 2026-12-27: issues first, then the pull request

The user watched the first version (pull request first, 44.3 s, not kept) and asked: "tos-chief video, can
start with issues then PR? tos chief start and it will pool for issues in ~/tos-issues folder. issues for all
repo can be written inside tos-issues folder. tos-chief picks up one and solve it. close the tab and next issue
will start. then it also polls for PR and finish it with PR demostration."

```
 first version (pull request first)            now (issues first)
┌─────────────────────────────────────┐      ┌───────────────────────────────────────────┐
│ 1 tos chief start                   │      │ 1 tos chief start: it watches ~/tos-issues│
│ 2 a review is requested: tab rev-2  │      │ 2 two tasks told to Claude: two issue     │
│ 3 Claude reviews, and waits         │      │   files, each with its `repo:` line       │
│ 4 a task told to Claude: one issue  │      │ 3 the poller opens a tab for the first    │
│ 5 the poller opens a tab for it     │      │ 4 its tab closed: the second issue starts │
│ 6 its tab closed: "issue done"      │      │ 5 a review is requested: tab rev-2        │
└─────────────────────────────────────┘      │ 6 Claude reviews, and waits               │
                                             └───────────────────────────────────────────┘
```

What this needs:

- **Two issues for one repository.** "The next issue starts" can only be shown with a second issue waiting for
  the same folder: issues for different folders are solved at the same time (`docs/chief.md`, "One at a time in
  each folder"). So Claude is told two tasks for `widgets` in one message, and writes two files, as the issue
  folder's `CLAUDE.md` tells it to ("One task, one file").
- **"For all your repositories" is said, and one repository is shown.** Each issue file's first lines name its
  folder (`repo: ~/widgets`), and the camera goes to that file. A second repository would open a second tab at
  the same time and make the story harder to follow in 47 s.
- **The second issue is solved and its tab closed off camera,** between scene 5 and scene 6, so that the tab
  bar is `1 tos-issues`, `2 tos-chief`, `3 rev-2` when the review starts: with an issue's tab still open, the
  tab `rev-2` would be cut off at the terminal's right edge
  ([finding](../findings/2026-12-27-reel-navigation-and-chief-video.md), "`tos chief`'s tour in 80×26 cells").
- **A tour of its own,** in `chief_reel.py`. `chief.py`'s tour, which the GIF is recorded from, is as it was:
  the user asked about the video.

The first version's scenes, for the record:

| Scene | Starts | The voice says | What shows | Caption |
|---|---|---|---|---|
| 1 | 0.0 s | "Meet tos chief. It hands your pull requests and your tasks to Claude Code, each in a tab of its own." | The end of the story first: four tabs, and Claude in the issue's tab, done. The camera moves in to the left | "Meet tos chief: Claude tabs for your pull requests and issues" |
| 2 | 6.6 s | "Start it with one command. Its poller asks GitHub which pull requests need you." | `tos chief start` typed; the tab `tos-chief` opens and its log starts | "`tos chief start`: its poller watches GitHub for you" |
| 3 | 11.8 s | "When your review is requested, it opens a tab, and Claude reviews the pull request in your clone." | The log's new lines and the tab `rev-2` in the tab bar, as the voice says "it opens a tab"; then that tab, where Claude reviews, sped up | "A review is requested: Claude starts by itself" |
| 4 | 18.0 s | "The review waits for you. Nothing is posted until you say so." | Claude's findings; the camera moves out to the whole terminal, the tab now `* rev-2` | "Nothing is posted until you say so" |
| 5 | 22.2 s | "It works through your tasks too. Tell Claude a task, and it writes it down as an issue." | The first tab: `cd tos-issues`, `tos claude`, the task typed; Claude writes the issue file, and the camera moves to the docs pane, where it opens: 1.3 s moving in, then 1.3 s on the file | "Tell Claude a task: it writes an issue file" |
| 6 | 28.8 s | "The poller finds the issue, and opens another Claude tab to solve it." | The poller's tab: a new line, and the tab `iss-…` in the tab bar; then that tab, where another Claude fixes `report.py`, sped up | "Another Claude solves it, in a tab of its own" |
| 7 | 33.3 s | "Close the tab, and the next issue starts." | `Ctrl+t` `x`; the tab is gone, and the poller's log says "issue done" | "Close the tab: the next issue starts" |
| 8 | 36.3 s | "tos chief comes with termos. Free and open source, for Linux and Mac. Find the links in the caption." | End card: the logo, "termos", "`tos chief`: Claude tabs for your pull requests and issues", "Comes with termos · free and open source", `termos.ji-eeo.com`, `github.com/hugegene/termos` | none |


## How it gets made

```
┌ scripts/demo/chief.py ─────────┐                       ┌ scripts/demo/chief_reel.py ──┐
│ the made-up repository, the    │ 1 the world, and the  │ tour(): the keys, and the    │
│ stand-in GitHub and `gh`, the  │──recording's set-up──▶│ moments it names. story():   │
│ helpers a tour is made of, and │  (recorded(), which   │ each scene's sentence, its   │
│ the GIF's own tour             │  runs the tour given) │ caption and its shots        │
└────────────────────────────────┘                       └──────────────┬───────────────┘
                                                                        │ 2 the scenes
┌ scripts/demo/reel.py ─────────────────────────────────────────────────▼───────────────┐
│ 3 Kokoro reads each sentence   4 Chrome draws the captions and the end card from      │
│ 5 each frame: the camera's view of the recording, on the frame   6 ffmpeg: H.264, AAC │
└───────────────────────────────────────────────┬───────────────────────────────────────┘
                                                ▼
                               dist/termos-chief-reel.mp4 (not in git)
```

- **Two tours, one world.** `chief.py`'s tour makes the GIF, pull request first. `chief_reel.py`'s tour makes
  the video, issues first, from the same repository, stand-in GitHub and helpers (`go_to`, `claude_works`,
  `first_pass_done`). A change to how `tos chief` names its tabs or writes its log reaches both through those.
- **`reel.py` is now also a library:** `make()`, `run()`, `arguments()`, `save_take()` and `pane_views()` are
  what the two video scripts share.
- **`reel.html`** has a second end card, `endchief`.
- **The login name:** the tour reads the screen about once a second while Claude works. The take keeps the
  stretches when your login name was on it, and no shot shows them
  ([the same rule in the first video](2026-12-21-reel-and-short.md#changed-2026-12-27-more-of-the-finders-navigation-and-a-second-video-for-tos-chief)).

## Options considered

| Question | Chosen | Not chosen, and why |
|---|---|---|
| One video or two | Two | **One video with a `tos chief` part:** about 93 seconds with two messages. See the first video's plan |
| The terminal's size | 80×26 cells at font size 30, as in the first video, with a camera | **A narrow terminal that fills the frame (60 columns):** the poller's log lines, 66 to 90 characters long, would wrap in the middle of words; the tab bar would cut the fourth tab to a few letters; the docs pane would leave Claude 36 columns |
| The closer view | The left 56 columns | **The left 52 columns** (the first video's width for the finder's preview): cuts "opened tab rev-2: Add a discount" four characters sooner. **66 columns:** the whole log line, but text only 1.2 times larger than in the whole terminal |
| The tour | A tour of its own, issues first (since the user's request of 2026-12-27) | **`chief.py`'s tour, with moments named** (the first version): its order is pull request first. **Changing `chief.py`'s order too:** the GIF would change with it, which wasn't asked |
| How "the next issue starts" is shown | Two tasks told at once, for one repository | **A second issue written by the script:** the viewer would not see where it came from. **An issue for a second repository:** it starts at once, beside the first, so nothing waits |
| How the issue appears | Told to a `tos claude` in `~/tos-issues`, as in the GIF | **Written by the script:** shorter, but the user chose the other way for the GIF on 2026-12-27, to show where issues come from |
| The voice | Kokoro `af_heart`, as in the first video | No voice: the user chose a voice-over for the first video |

## Steps

1. ~~`scripts/demo/record.py`: `Demo.look()` notes where the panes are; every screen read is kept
   (`Demo.looks`), and `private_stretches()` turns them into the stretches when the login name showed.~~ **Done.**
2. ~~`scripts/demo/reel.py`: the parts both videos use become functions; shots leave out the stretches when the
   login name showed.~~ **Done.**
3. ~~`scripts/demo/chief.py`: the tour names its moments; `recorded()` holds the recording's set-up for both
   scripts.~~ **Done.**
4. ~~`scripts/demo/chief_reel.py` and the end card in `reel.html`.~~ **Done.**
5. ~~A trial with `--stand-in`, then the take with Claude Code; look at the frames.~~ **Done:** see "Checked".
6. ~~`CLAUDE.md`: `chief_reel.py` in the layout.~~ **Done.**
7. ~~*2026-12-27, the user's request:* issues first. `chief.py`: its tour without the video's moments again,
   and `recorded()` takes the tour to run. `chief_reel.py`: a tour of its own and the new scenes. `reel.html`:
   the end card says "issues and pull requests". A trial with `--stand-in`, a new take, the frames looked
   at.~~ **Done:** see "Checked: issues first".
8. *(user)* Watch it with sound. Claude can check the pictures, not hear the voice.
9. ~~*(with the user's go-ahead)* Post it, and write the links into
   [the marketing plan](2026-11-13-marketing.md).~~ **Posted 2026-12-27:** see below.

## Posted 2026-12-27

The user's words: "post both videos to facebook and youtube with attractive marketing captions".

| Where | Link |
|---|---|
| Facebook Reel, on the Jieeo Page | https://www.facebook.com/reel/2209258729959623 |
| YouTube Short, on the Jieeo channel | https://www.youtube.com/shorts/DG4FdkNvbkk (also https://www.youtube.com/watch?v=DG4FdkNvbkk) |

Both are public. The title on both is "Hand Claude Code your tasks and pull requests: tos chief". The words are
`dist/termos-chief-reel_caption.txt` and `dist/termos-chief-reel_youtube.txt`. The first video was posted with
it: [its links, and how both were posted](2026-12-21-reel-and-short.md#posted-2026-12-27).

## Checked (2026-12-27): issues first

All measured in [the finding](../findings/2026-12-27-reel-finder-command-and-chief-issues-first.md).

| Check | Result |
|---|---|
| A trial with stand-ins for GitHub and Claude Code | 52 s recorded, filmed as 47.1 s. The second issue's tab opened in the same second as the first issue was done; every caption fits in two lines |
| The take with the real Claude Code | 82.0 s recorded, kept in `dist/termos-chief-reel-take/`. Claude wrote the two issue files in under 9 s. The first issue was solved 12.3 s after its tab opened and the second 11.8 s after; the review was ready 9.5 s after its tab opened |
| The second issue starts when the first one's tab is closed | Yes: the poller's log says "issue done" and "opened tab iss-widgets-report-header-li" in the same second, and the tab appears |
| The video | `dist/termos-chief-reel.mp4`: 47.1 s, 1080×1920 pixels, 30 frames a second, H.264 and AAC, 7.7 MB |
| The pictures | Looked at, a frame every 1.3 s: every scene shows what the table at the top says |
| The login name | In no frame of the recording: every frame was searched for the picture of the name, and the take's own check found nothing |
| The GIF's script, `scripts/demo/chief.py`, with its own tour | Run with `--stand-in` into a scratch file: 53 s, 832×662 pixels, 0.6 MB, as before. `docs/images/chief-demo.gif` was not made again |
| The voice with the pictures | **Not checked:** Claude can't hear it |

**To change the video without recording again:** `python3 scripts/demo/chief_reel.py --take dist/termos-chief-reel-take`.

## Checked (2026-12-27): the first version, pull request first

This version's video and take are not kept.

All measured in [the finding](../findings/2026-12-27-reel-navigation-and-chief-video.md), "The takes".

| Check | Result |
|---|---|
| A trial with stand-ins for GitHub and Claude Code, in the video's terminal | 54.6 s recorded, filmed as 43.1 s; the tab bar, the log lines and the captions were as planned |
| The take with the real Claude Code | 85.8 s recorded, kept in `dist/termos-chief-reel-take/`. Claude reviewed in 7.9 s, wrote the issue file in 15.9 s and solved it in 11.0 s |
| The video | `dist/termos-chief-reel.mp4`: 44.3 s, 1080×1920 pixels, 30 frames a second, H.264 and AAC, 8.2 MB |
| The issue file can be read | Not in the first film (1.3 s). Scene 5 was made 1.2 s longer and the take filmed again, without recording again |
| The login name | The take says it never showed (`"private": []`), and a search of all 2,574 frames for the name's picture found it in none |
| The pictures | Looked at, a frame every 1.5 s: every scene shows what the table above says |
| `chief.py` still makes its animation, after its `main()` moved into `recorded()` | Yes, with `--stand-in`, into a scratch file: 0.5 MB, 54 s, 832×662 pixels. `docs/images/chief-demo.gif` was not made again |
| The voice with the pictures | **Not checked:** Claude can't hear it. The sentences' lengths and pauses were measured, and each shot is timed to them |

