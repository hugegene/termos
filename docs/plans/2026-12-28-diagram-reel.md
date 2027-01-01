# Plan: a third marketing video, which explains `tos chief` with an animated analogy

**Status:** **second version made and posted 2026-12-29** (`dist/termos-diagram-reel.mp4`, 44.5 s;
[the links](#posted-2026-12-29)); not on the README; the site
plays it [beside the recording of `tos chief`](#changed-2026-12-29-a-player-on-the-site-beside-the-recording) · **Changed:** 2026-12-28,
[the user watched the first version and asked for another](#changed-2026-12-28-only-tos-chief-as-a-kitchen);
2026-12-29, [what building the second version changed](#changed-2026-12-29-what-building-the-second-version-changed)
· **Date:** 2026-12-28 · **Asked by:** the user ("Can create another promo video for termos? This time use
diagrams to explain instead of showing the tos terminal"), through the issue
`~/tos-issues/doing/2026-12-28-1839-termos-promo-video-with-diagrams.md` · **Findings:**
[drawing the frames with Chrome, and the first version's voice](../findings/2026-12-28-diagram-reel.md),
[the second version's voice and pictures](../findings/2026-12-29-diagram-reel-kitchen.md) ·
**Builds on:** [the first marketing video](2026-12-21-reel-and-short.md), whose voice, frame and end card it
uses, [the `tos chief` video](2026-12-27-chief-reel.md) and [get termos found and used](2026-11-13-marketing.md)

## Decision

**A third video, `dist/termos-diagram-reel.mp4`, about `tos chief` only, told as a restaurant kitchen.** 44.5
seconds ([finding](../findings/2026-12-29-diagram-reel-kitchen.md); first estimated at 47), 1080×1920 pixels,
with the same synthetic voice, captions, frame and end card as the two videos that exist. No scene shows the tos terminal: every picture is a
drawing.

The video first shows a kitchen at work, then keeps the same picture and changes its names to termos's:

| In the kitchen | In termos | The user's words (2026-12-28) |
|---|---|---|
| An order ticket | An issue: one Markdown file, which names its repo | |
| The rail that every ticket goes on | The folder `~/tos-issues` | "every issues for all repos are written to tos-issue folder" |
| The waiter, who only writes orders | You, who only write issues | "you only write to tos-issue" |
| The chef, who watches the rail | `tos chief`, whose poller lists the folder every 5 seconds | "tos-chief watches this folder" |
| The cook that the chef hands an order to | A new `tos claude` tab, which solves the issue | "and start a new tos claude tab to solve it" |
| A station (the grill, the pastry): one order at a time | A repo (`~/widgets`, `~/website`): at most one tab; the next issue waits in the folder until that tab closes | "at most tos claude tab per repo" |
| A second rail, for other orders | GitHub: pull requests that need you | "tos chief also watches PR on github" |

**Why a kitchen** ("find an analogy and animate it"):

- **"Chef" is the French word for "chief".** The name does half of the explaining: `tos chief` is the chef.
- **Its rule is the one that needs explaining.** A station cooks one order at a time and the next ticket waits
  on the rail. That is `tos chief`'s "one issue at a time in each folder" (`docs/chief.md`, "One at a time in
  each folder").
- **It moves.** Tickets drop onto a rail and travel to a station; a recording of a terminal can't show that,
  and boxes with arrows alone don't.

**Posting, the README, the site:** posted on 2026-12-29, at the user's word, to Facebook and YouTube
([the links](#posted-2026-12-29)). The README and the site do not show it: they keep the first two videos.

## The video, scene by scene

The frame is the first video's: the brand row, the caption, then a space of 1020×1100 pixels where the other
two videos show the terminal. Here that space holds the drawing.

```
      1080 pixels
┌──────────────────────┐ 0
│ logo + "termos"      │    the brand row, at 104
│ the caption, 2 lines │    208 to 448; it changes with the voice's sentences
├──────────────────────┤ 470
│ the drawing:         │    1020×1100 pixels: the kitchen, which becomes termos
│ one for each scene   │
├──────────────────────┤ 1570
│ left empty,          │    350 pixels: both apps draw the title, the account's name and buttons here
│ the logo's waves     │
└──────────────────────┘ 1920
```

The first scene is one drawing, in four rows. Its names are the kitchen's until the fourth sentence, then
termos's (after the `→`):

```
 ┌ the waiter → you ┐
 └────────┬─────────┘
          │ 1 writes an order → you write an issue
          ▼
 the rail → ~/tos-issues
 ═══╤══════════════╤══════════════╤═══
 ┌──┴─────────┐ ┌──┴─────────┐ ┌──┴─────────┐   tickets → issues, each with a coloured tag:
 │ GRILL      │ │ GRILL      │ │ PASTRY     │   its station → its repo (~/widgets, ~/widgets,
 │ burger     │ │ steak      │ │ apple tart │   ~/website)
 └────────────┘ └────────────┘ └────────────┘
          ▲
          │ 2 watches the rail → looks every 5 seconds
 ┌────────┴─────────────────┐
 │ the chef → tos chief     │
 └───┬──────────────────┬───┘
     │ 3                │ 3   hands each order to a cook → opens a new tab for each issue
     ▼                  ▼
 ┌ GRILL → ~/widgets ─┐ ┌ PASTRY → ~/website ┐
 │ the cook →         │ │ the cook →         │   a ticket travels here from the rail;
 │ a tos claude tab   │ │ a tos claude tab   │   "cooking…" → "solving…"
 └────────────────────┘ └────────────────────┘
```

A scene's sentences are its **beats**: each beat is a step of the drawing, and may change the caption. The
scenes start at 0.0, 31.3 and 36.5 s, and the first scene's sentences at 0.3, 3.5, 6.9, 11.7, 14.4, 18.8, 21.4,
26.0 and 28.2 s ([finding](../findings/2026-12-29-diagram-reel-kitchen.md)).

| Scene | The voice says (one beat a line) | What the drawing shows | Caption |
|---|---|---|---|
| 1 `kitchen` | "In a busy kitchen, every order goes on one rail." | The kitchen: the waiter, the rail, the chef and two stations, the grill and the pastry. Arrow 1, the waiter to the rail: "writes an order". Three tickets drop onto the rail: a burger and a steak for the grill, an apple tart for the pastry | "In a kitchen, *every order* goes on one rail" |
| | "The chef watches the rail, and hands each order to a cook." | Arrow 2, the chef to the rail: "watches the rail". Arrows 3, the chef to each station: "hands each order to a cook". The burger's ticket travels to the grill and the tart's to the pastry; both start cooking | "The chef hands *each order* to a cook" |
| | "Each station cooks one order at a time. When it's done, the next one starts." | The steak's ticket is still on the rail, marked "waits": the grill is busy. The burger is marked "served" and its ticket goes; the steak's ticket travels to the grill | "*One order at a time* at each station" |
| | "tos chief is that chef, for Claude Code." | The tickets and the arrows go. The picture stays and its names change, one after another, each part's frame turning yellow as its name does: the chef to `tos chief`, the rail to `~/tos-issues`, the waiter to "you", the grill and the pastry to the repos `~/widgets` and `~/website`, each with "no tab open" | "`tos chief` is *that chef*, for Claude Code" |
| | "Every issue, for all your repos, goes in one folder: tos issues." | Two issues drop onto the rail, each with its repo as its tag: `~/widgets`, "Export to CSV", and `~/website`, "Dark mode". The rail and its name turn yellow at "tos issues" | "*Every issue*, for all your repos, goes in one folder" |
| | "That folder is the only place you write." | "You" turns yellow. Arrow 1, you to the folder: "you write an issue". A third issue drops in: `~/widgets`, "Fix the login" | "It's the *only place* you write" |
| | "tos chief watches it, and opens a new Claude tab to solve each issue." | Arrow 2, `tos chief` to the folder: "looks every 5 seconds". Arrows 3 to each repo: "opens a new tab for each issue". A `tos claude` tab appears in each repo, and the first two issues travel into them: "solving…" | "A new `tos claude` tab opens for *each issue*" |
| | "At most one tab for each repo." | "Fix the login" is still in the folder, marked "waits": `~/widgets`, whose frame turns yellow, has its tab | "At most *one tab* for each repo" |
| | "Close it, and the next issue starts." | The tab in `~/widgets` is marked "tab closed" and goes, with "Export to CSV". A new tab opens there, and "Fix the login" travels into it: "solving…" | "Close it, and *the next issue* starts" |
| 2 `github` | "tos chief watches GitHub too, for pull requests that need you." | Two rails side by side: `~/tos-issues` ("your issues") with an issue, and GitHub ("pull requests"). `tos chief` below them ("watches both"), with an arrow to each: 1 "every 5 seconds", 2 "every minute". A pull request, "PR #2: Please review", drops onto GitHub's rail. Arrow 3, "opens a tab": a `tos claude` tab, `rev-2`, opens, and the pull request travels into it: "reviewing…" | "It watches *GitHub* too, for your pull requests" |
| 3 `end` | "tos chief comes with termos. Free and open source, for Linux and Mac. Find the links in the caption." | The first video's end card: the logo, "termos", "The terminal workspace for Claude Code", `termos.ji-eeo.com`, `github.com/hugegene/termos` | none |

**What each sentence claims, checked against `docs/chief.md`:**

| Claim | Where it is from |
|---|---|
| Every issue is one Markdown file in one folder, such as `~/tos-issues`, and names the folder Claude should work in on a `repo:` line | "The issue queue" |
| The poller looks at that folder every 5 seconds (`ISSUE_POLL_SECS`) | "Following one issue", step 2 |
| It opens a tab for the issue and starts `tos claude` there, in the issue's repo | "Following one issue", step 3 |
| Issues for different folders are solved at the same time; a second issue for the same folder stays in `todo/` until the first one's tab closes | "One at a time in each folder" |
| Closing the tab is what says "done", and the next issue for that folder then starts | "Following one issue", steps 4 and 5 |
| The poller searches GitHub every 60 seconds (`POLL_SECS`), and opens the tab `rev-N` when your review is requested | "How PRs are found", and the table of tabs |

Two simplifications, so that the picture stays a kitchen:

- **"The only place you write."** You write the issue, or tell a Claude that you started in `~/tos-issues` to
  write it. You still talk to Claude in the tab that solves it.
- **"A repo."** `tos chief` counts by the folder on the `repo:` line, so two worktrees of one repository can
  each have a tab. The video says "repo", as the user does.

## Example: one beat, from the words to the frames

The beat "At most one tab for each repo.", the eighth of scene 1:

1. `diagram_reel.py` holds the beat: its sentence and its caption. Kokoro reads the sentence: a clip of 1.90
   seconds ([finding](../findings/2026-12-29-diagram-reel-kitchen.md)).
2. The script lays the beats end to end, with 0.3 s of quiet before a scene's first sentence, 0.35 s between
   sentences and after the last. That gives this beat its start, 25.96 s, and the page gets the whole
   timetable: each scene's start and end, each beat's start, each caption's start and end.
3. In `diagram_reel.html`, the mark "waits" under the issue "Fix the login" carries `data-in="7+0.5"`: "0.5 s
   into beat 7 of my scene, grow into place", which is 26.46 s. The frame of `~/widgets` carries
   `data-on="3+1.6 7+0.3"`: yellow from 26.26 s, as it was once before, when its name changed.
4. For frame 797 (26.567 s) the script asks the page for `show(26.567)`. The page sets every element from that
   time alone: the mark, which takes 0.4 s to grow, is a quarter of the way there. Chrome's picture of the
   page is the frame.
5. ffmpeg gets the frames in order and the voice's track, and writes the video.

## How it gets made

```
┌ scripts/demo/diagram_reel.py ───────┐ 1 each sentence        ┌──────────────────────┐
│ the scenes: for each beat, its      │───────────────────────▶│ Kokoro, voice        │
│ sentence and its caption            │◀──2 a sound clip each──│ af_heart             │
│                                     │                        └──────────────────────┘
│ the timetable: when each scene,     │ 3 the timetable, then  ┌──────────────────────────────────┐
│ beat and caption starts and ends    │   show(t) for each     │ Chrome, headless, one page:      │
│                                     │───frame (the DevTools─▶│ diagram_reel.html (the drawings, │
│                                     │   protocol, on a pipe) │ SVG, set from the time t alone)  │
│                                     │◀──4 the frame, a PNG───│ + reel.css + logo.svg            │
└──────────────┬──────────────────────┘                        └──────────────────────────────────┘
               │ 5 the frames, 30 a second, and voice.wav
               ▼
            ffmpeg ──▶ dist/termos-diagram-reel.mp4 (H.264, AAC; not in git: `/dist` is ignored)
```

- **No recording.** Nothing runs `tos`, Ghostty or Claude Code: the video is made from the two files and the
  voice, in a few minutes, and comes out the same each time.
- **The page is set from the time alone.** `show(t)` computes every position and opacity from `t`; the page
  has no CSS transitions or timers. So a frame can be made alone, in any order, and looked at:
  `--look DIR` writes a picture every half second there instead of the video.
- **Shared with the other two videos** (`scripts/demo/reel.py`): Kokoro's reading and its cache (`speak`), the
  voice's track and the ffmpeg command (`voice_track`, `encode`), the frame's look and the end card
  (`reel.css`, which `reel.html` and `diagram_reel.html` both use).

## Changed 2026-12-28: only `tos chief`, as a kitchen

The first version (below) was an overview of all of termos in five diagrams. The user watched it and wrote:
"nope only do it for tos chief, no need finder. say that every issues for all repos are written to tos-issue
folder. you only write to tos-issue. tos-chief watches this folder. and start a new tos claude tab to solve
it. at most tos claude tab per repo. tos chief also watches PR on github. find an analogy and animate it."

| | First version | Second version |
|---|---|---|
| **About** | All of termos: the docs pane, the finder, sessions, `tos chief` | `tos chief` only: the issue folder, a tab for each issue, one tab for each repo, and GitHub |
| **How it explains** | Five diagrams of boxes and numbered arrows | One analogy, a kitchen, shown at work; then the same picture with termos's names. The numbered arrows stay |
| **The file** | `dist/termos-diagram-reel.mp4`, 49.6 s | The same name: the second version replaces the first |
| **The scripts** | `scripts/demo/diagram_reel.py` and `diagram_reel.html` | The same two files, with a new story and new drawings. What draws the frames is unchanged |

Analogies considered for the second version:

| Analogy | Why not |
|---|---|
| **An office: one in-tray, a chief of staff, a desk for each project** | It fits, but a tray and desks are boxes again: nothing in it moves in a way a viewer knows |
| **A post office sorting letters into boxes** | Sorting has no "one at a time": a box takes any number of letters |
| **An airport: the tower, one runway for each repo** | "One at a time" is there, but nobody writes the planes: "you only write to the folder" has no counterpart |

## Changed 2026-12-29: what building the second version changed

| Planned | Built | Why |
|---|---|---|
| About 47 seconds | 44.5 seconds | Kokoro reads the 11 sentences in 36.9 s, and no pause had to be added: each step fits inside its own sentence |
| Each arrow 3 has its own words | Both carry only the number 3; their words stand once, between them | Words beside a slanted arrow touched its head |
| The names change one after another | The same, and each part's frame turns yellow for 0.6 s as its name changes | Small words changing in large boxes did not draw the eye; the change of names is the point of the analogy |
| A ticket appears on the rail | It slides down from under the rail, as from a ticket printer | It is what a kitchen's tickets do |
| An issue's tag is `repo: ~/widgets` | `~/widgets`, in larger letters, and "repo" beside the repo's own tag | The longer tag only fitted in letters 25 pixels high |
| "Close it": the tab closes | The tab shows "tab closed" for 0.4 s before it goes; in the kitchen, "served" | What closes, and that it is the end of that issue, has to be seen |

## The first version (replaced on 2026-12-29)

An overview of all of termos in five animated diagrams, 49.6 seconds, made and shown to the user on
2026-12-28. The second version, made just after midnight, has its file's name and so replaced it. Its scenes: Claude Code in a terminal with its work in three other windows, which termos brings
into one; `tos claude` and the docs pane; the finder previewing five kinds of file; a session that keeps
running when its window closes; `tos chief`; the end card. Its measurements are in
[the first finding](../findings/2026-12-28-diagram-reel.md). What it settled, and the second version keeps:

- **The choices the issue left open:** the length and shape of the other two videos (upright, 1080×1920,
  under a minute), the same voice and captions, numbered arrows as in this repository's docs, and no posting.
- **How the frames are drawn:** one headless Chrome, driven over its DevTools pipe, makes a frame in 0.1 s.
- **The first frame is a whole picture,** not an empty background: both apps show it before the video plays.
- **`reel.css` and `reel.py`'s two functions:** the two videos that exist were made again from their kept
  recordings after that change and came out the same, stream for stream.

Options considered for the first version, which still hold:

| Option | Why not |
|---|---|
| **Landscape, 1920×1080** | Reels and Shorts are upright, and that is where the marketing plan posts its videos |
| **No voice, captions only** | The user chose a voice-over for the first video (2026-12-21), and a series sounds like one |
| **Plain-text diagrams, as in the docs,** in a terminal font | They would look like the terminal that the request asks to leave out, and box-drawing characters can't be animated part by part |
| **Draw the frames with Pillow** | Text, round corners and arrows are a few lines of SVG and CSS, and many of Pillow's. Chrome already draws the other videos' captions and cards |
| **Start Chrome once for each frame,** as `reel.py` does for its stills | About 1,400 frames; a start of Chrome is most of a second (an **estimate**) |
| **Diagrams over a recording of the terminal** | The request: diagrams "instead of showing the tos terminal" |

## Steps

1. ~~Move the frame's look to `scripts/demo/reel.css`, make `reel.py`'s voice track and ffmpeg command
   functions, and check that the two videos that exist come out the same.~~ **Done** (first version).
2. ~~Write `scripts/demo/diagram_reel.html` and `scripts/demo/diagram_reel.py`.~~ **Done** (first version).
3. ~~Second version: write the new story in `diagram_reel.py` and the two new drawings, `kitchen` and `github`,
   in `diagram_reel.html`; the first version's five drawings go.~~ **Done.**
4. ~~Read the sentences with Kokoro, look at where their pauses are (`--pauses`), and time each step of the
   drawings to them. Look at the pictures (`--look`) and fix what is wrong.~~ **Done:** five things changed
   ([finding](../findings/2026-12-29-diagram-reel-kitchen.md), "The pictures").
5. ~~Make `dist/termos-diagram-reel.mp4`; check that the two videos that exist are unchanged (their
   SHA-256).~~ **Done:** 44.5 s, 3.7 MB, made in 1 minute 9 seconds; the two are unchanged.
6. ~~Write the second finding; bring `CLAUDE.md`, the marketing plan's note and the issue's `## Result` up to
   date.~~ **Done.**
7. ~~*(user)* Watch it with sound: Claude can look at the frames but can't hear the voice. Posting it, and
   showing it on the README or the site, wait for the user to ask.~~ **Posted 2026-12-29,** at the user's
   word: see [below](#posted-2026-12-29). Not on the README; the site plays it since
   [later that day](#changed-2026-12-29-a-player-on-the-site-beside-the-recording).

**To change the video:** the words and captions are in `STORY` in `scripts/demo/diagram_reel.py`, and the
drawings, with the time of each step, in `scripts/demo/diagram_reel.html`. `python3
scripts/demo/diagram_reel.py --look <folder>` writes a picture every half second to check a change, and
`--pauses` prints where each sentence's pauses are. Then `python3 scripts/demo/diagram_reel.py` makes the
video again; a changed sentence is read again by Kokoro, and everything after it moves with its length.

## Posted 2026-12-29

The user was sent the second version, and then said: "post the video to youtube and facebook".

| Where | Link |
|---|---|
| Facebook Reel, on the Jieeo Page | https://www.facebook.com/reel/1198149126131693 |
| YouTube Short, on the Jieeo channel | https://www.youtube.com/shorts/KpNb1UbvL1o (also https://www.youtube.com/watch?v=KpNb1UbvL1o) |

- Both are public. The title on both is "Run Claude Code like a kitchen: tos chief".
- **How:** with the skills `facebook:post` (`--page jieeo`) and `youtube:post` (`--channel jieeo`), a dry run of
  each first, as the first two videos were posted.
- **The words** are in `dist/`, beside the video: `termos-diagram-reel_caption.txt` for Facebook and
  `termos-diagram-reel_youtube.txt` for YouTube.
  - Facebook's first line: "A busy kitchen runs on one rail of orders and a chef who hands each one to a cook.
    tos chief does that for Claude Code."
  - Then, on both: the site's and the repository's addresses, what the video says as four short points, and
    six hashtags on Facebook, five on YouTube.
- **YouTube:** it took the video as a Short, in the category Science & Technology (28), with the tags "claude
  code, ai agents, tos chief, issues, pull requests, github, terminal, open source". The "synthetic media"
  declaration was left off, as for the first two videos: drawings with a generic synthetic voice are nothing a
  viewer could take for a real person or event.
- **Checked:** YouTube names the video by its title and the channel Jieeo, and the video plays in a YouTube
  player in a page ([finding](../findings/2026-12-29-jieeo-links-on-readme-and-site.md)).
- **The Reel on Facebook:** it is the first post on the Jieeo Page, as a browser that is not signed in sees the
  Page ([finding](../findings/2026-12-29-jieeo-links-as-served.md)). The Reel's own page was not opened.
- **Not checked:** the sound, because Claude can't hear the video.
- **The README and the site:** the user asked for this video in place of the recording of `tos chief` on both,
  and took that back after it was built on this machine. Both pages keep the first two videos, and got links to
  Jieeo's YouTube channel and Facebook Page
  ([the change](2026-12-28-videos-on-readme-and-site.md#changed-2026-12-29-links-to-jieeos-youtube-channel-and-facebook-page)). Later that
  day the site also got [a link to this video](#changed-2026-12-29-a-link-on-the-site), and then
  [a player](#changed-2026-12-29-a-player-on-the-site-beside-the-recording).

## Posted on X 2027-01-01

The user's words: "post the tos finder video and the tos chief diagram video to X too". This video is at
https://x.com/Jieeo00/status/2138853360388518370, on Jieeo's account, @Jieeo00.

- **How:** with the skill `x:post` (`--account jieeo`), a dry run first. The other video of the two is in
  [its own plan](2026-12-21-reel-and-short.md#posted-on-x-2027-01-01).
- **The words** are in `dist/termos-diagram-reel_x.txt`: shorter than on Facebook, because X allows 280 characters. They keep
  the site's address, because the video says the links are in the caption. X charges about $0.20 for a post
  with a link, and $0.015 for one without (its price list of 2026-12-26).
- X's "made with AI" declaration was left off, as YouTube's was.
- **Not checked:** how the post looks on X, and the sound.

## Changed 2026-12-29: a link on the site

**Asked by** the user: "can we add the tos chief video with diagrams as a link to termos github page too", in
the issue `~/tos-issues/doing/2026-12-29-0849-termos-site-link-to-chief-diagram-video.md`.

**Decision:** the `tos chief` section of `site/index.html` gets one line with a link to the video on YouTube,
right under the line about the recording. The recording and its player stay, and there is no second player,
because the user asked for a link. The README is unchanged: the user named only the site.

```
┌─ site/index.html, section "tos chief" ───────────────┐
│ [player: the terminal recording]                     │
│ In 47 seconds: … Watch it on YouTube                 │
│ The same idea in drawings:                           │
│   tos chief explained as a kitchen ──────────────────┼─┐
│ The tos chief guide · …                              │ │ 1. a click
└──────────────────────────────────────────────────────┘ ▼
                              youtube.com/shorts/KpNb1UbvL1o
```

**Example:** a visitor who has watched the recording reads "The same idea in drawings", clicks "tos chief
explained as a kitchen", and YouTube opens the 44.5-second video.

**Steps:**

1. `site/index.html`: the line with the link.
2. `CLAUDE.md`: where the third video is linked.
3. Look at the section on a wide window and at 390 pixels wide.
4. **After the user says to push:** look at the page as it is served.

Steps 1 to 3 are done (2026-12-29). In Chrome, from the files on this machine, the new line is on one line in a
window 1280 pixels wide and on two at 390, and the player with the recording is still there. YouTube names the
linked video "Run Claude Code like a kitchen: tos chief". Step 4 followed the
push of commit `1de62d2`: `https://termos.ji-eeo.com/` served `site/index.html`, byte for byte.

## Changed 2026-12-29: a player on the site, beside the recording

**Asked by** the user, after the link above was live: "instead of The same idea in drawings: tos chief explained
as a kitchen, a 45-second video on YouTube, can we embed the video side by side with the other tos chief video".
This replaces the line with the link.

**Decision:** the `tos chief` section of the site has two YouTube players side by side, the recording on the
left and this video on the right, each with its caption and its own "Watch it on YouTube" link. Where two don't
fit, as on a phone, this video goes below the recording. The README is unchanged.

```
┌─ site/index.html, section "tos chief" ───────────────┐
│ ┌─ player ────────────┐    ┌─ player ────────────┐   │
│ │ the recording       │    │ the kitchen         │   │
│ └─────────────────────┘    └─────────────────────┘   │
│  In 47 seconds: …           In 45 seconds: …         │
│          The tos chief guide · …                     │
└──────────────────────────────────────────────────────┘
```

**Example:** a visitor on a laptop sees both videos at once and presses play on the kitchen; it plays in the
page. On a phone they scroll past the recording to reach it.

**Steps:** 1. `site/index.html`. 2. `CLAUDE.md`. 3. Look at it 1280, 768 and 390 pixels wide. 4. **After the
user says to push:** look at the page as it is served.

Steps 1 to 3 are done (2026-12-29). In Chrome, from the files on this machine, the two players are side by side at
1280 and at 768 pixels wide (slightly smaller at 768), and one above the other at 390. Step 4 waits for the push.
