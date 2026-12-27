# Finding: the finder opened with its command, and the `tos chief` video with issues first

**Date:** 2026-12-27 · **Plans:** [the marketing video](../plans/2026-12-21-reel-and-short.md), its paragraph
"the finder is opened with its command", and [the video of `tos chief`](../plans/2026-12-27-chief-reel.md), its
section "Changed 2026-12-27: issues first, then the pull request" · **Earlier the same day:**
[the two videos as first made](2026-12-27-reel-navigation-and-chief-video.md)

## Question

The user watched the two videos and asked for two changes: "can show the tos finder command in termos-reel.mp4
too", and for the `tos chief` video, "can start with issues then PR? … tos-chief picks up one and solve it.
close the tab and next issue will start. then it also polls for PR and finish it with PR demostration." These
facts decided how:

1. **What does the screen do when `tos finder` is typed in a new tab, and how soon is the finder there?** The
   camera's view and the length of the shot depend on it.
2. **How long is each new sentence of the voice-over, and where are its pauses?** They set each video's length
   and when each key press has to show.
3. **Does the issues-first tour run?** Does the second issue start when the first one's tab is closed, and is
   there room in the tab bar for the pull request's tab afterwards?
4. **Do the takes with Claude Code come out right,** and does the login name show?

## Method

The user's Linux machine (Linux 6.8.0-155-generic x86_64), `target/release/tos` 0.4.23, Ghostty on Xvfb, ffmpeg
6.1.1, Python 3.12.3 with Pillow 12.3.0, kokoro-onnx and OpenCV 5.0.0, Claude Code 2.1.358.

```bash
# 1. the finder's part without Claude Code: record.recording(use_claude=False) at 80×26 cells and font size
#    30, the plan written by the script, then reel.finder_tour(); frames of raw.mkv looked at
# 2. kokoro.create(sentence, voice="af_heart"); the pauses are stretches of 100 ms or more whose loudness
#    (RMS over 20 ms) is under 0.012
# 3. the issues-first tour with stand-ins for GitHub and Claude Code
python3 scripts/demo/chief_reel.py --stand-in --take <scratch>/chief-trial2 --out <scratch>/chief-trial2.mp4
# 4. the takes
python3 scripts/demo/chief_reel.py --take dist/termos-chief-reel-take
python3 scripts/demo/reel.py --take dist/termos-reel-take \
    --video ~/ghibli-video/output/full_v5_depth8/babyplayful_ghibli.mp4 \
    --image ~/ghibli-video/output/t2v/flying_baby.mp4
ffprobe -show_entries format=duration,size:stream=codec_name,width,height,r_frame_rate,nb_frames <video>
# the login name, in every frame of a take: `word` is its picture, 189×41 pixels, cut from a frame of an
# earlier take where it showed; a frame has the name when the score is 0.9 or more
score = cv2.matchTemplate(grey_frame, word, cv2.TM_CCOEFF_NORMED).max()
```

## Results

### 1. `tos finder` typed in a new tab (without Claude Code, 44.0 s recorded)

| Moment | Seconds | In the frames |
|---|---|---|
| `to_tab`: `Ctrl+t` `n` | 3.06 | At 3.4 s: a second tab, `2 bakery`, with a shell at `~/bakery $` |
| `to_command`: typing starts | 4.74 | At 5.0 s: `~/bakery $ tos fin`. At 5.4 s: `~/bakery $ tos finder` |
| `finder`: `Return` | 5.49 | At 5.7 s the finder is there, on `plans/`, with its preview |
| `opened` | 7.44 | No change since 5.7 s |

- The finder's tab is the first in the tab bar and has no number: `finder ×`, `1 bakery ×`, `2 bakery ×`.
- The new tab's shell starts in the folder of the tab it was opened from, `~/bakery`, and its prompt is in the
  top left corner, where the prompt of scene 2 (`tos claude`) is.
- The rest of the finder's part ran as before: `→`, `←`, eight times `↓`, `/pdf`, `/croissant`, `t`, `]`.

### 2. The voice (Kokoro, `af_heart`)

| Sentence | Seconds | Speech, between the pauses (seconds into the sentence) |
|---|---|---|
| "Open the built-in finder with one command. Step into a folder, there's the plan, and step back out." | 5.95 | 0.02–2.16 · 2.68–3.74 · 4.04–5.20 · 5.32–5.94 |
| "Meet tos chief. It hands your tasks and your pull requests to Claude Code, each in a tab of its own." | 6.04 | 0.02–0.90 · 1.42–4.38 · 4.70–6.02 |
| "Start it with one command. Its poller watches one folder for issues." | 4.07 | 0.04–1.28 · 1.74–4.06 |
| "Issues for all your repositories go in that folder. Tell Claude your tasks, and it writes them down." | 5.65 | 0.04–2.26 · 2.40–2.74 · 3.22–4.38 · 4.58–5.64 |
| "The poller picks one up, and opens a Claude tab to solve it." | 3.33 | 0.04–1.02 · 1.40–3.22 |
| "Close the tab, and the next issue starts by itself." | 2.99 | 0.08–0.80 · 1.08–2.78 |
| "It watches GitHub too. When your review is requested, Claude reviews the pull request in your clone." | 5.85 | 0.02–1.44 · 1.94–3.30 · 3.58–5.74 |
| "The review waits for you. Nothing is posted until you say so." (unchanged) | 3.63 | 0.02–1.14 · 1.50–3.52 |

- The finder's first sentence is 1.13 s longer than the one it replaces (4.82 s).
- The eight sentences of the `tos chief` video, with its unchanged last one (6.34 s), take 37.90 s; as scenes,
  with 3 s of extra time in three of them and the end card's extra second, 47.1 s.
- Phonemes: "tos finder" is `tˈɑːs fˈaɪndɚ`.

### 3. The issues-first tour with stand-ins (52 s recorded, filmed as 47.1 s)

The poller's log, read from the frames (its lines are cut at the camera's edge):

```
23:24:42  poller started as @sam; activity after 2026-12-27T15:24:4…
23:24:42  issue queue: ~/tos-issues; looked at every 1s
23:25:02  opened tab iss-widgets-export-button: The export button does nothing
23:25:11  issue done: 2026-12-27-1530-widgets-export-button.md (its tab closed)
23:25:11  opened tab iss-widgets-report-header: The report has no header line
23:25:18  issue done: 2026-12-27-1531-widget… (its tab closed)
23:25:21  new review job: acme/widgets#2 Add…
23:25:22  opened tab rev-2: Add a discount t…
```

- The second issue's tab opened in the same second as the first issue was done.
- While both issue files waited, only the first issue had a tab: the second stayed in `todo/`.
- With both issues' tabs closed, the tab bar at the review is `1 tos-issues ×`, `2 tos-chief ×`, `3 rev-2 ×`,
  all inside the camera's closer view of 56 columns.
- Every caption fits in two lines.

### 4. The takes

#### The `tos chief` video, issues first (kept: `dist/termos-chief-reel-take/`)

```
recorded 82 s into …/termos/dist/termos-chief-reel-take
    0.0 s,  6.7 s: Meet tos chief. It hands your tasks and your pull requests t
    6.7 s,  4.7 s: Start it with one command. Its poller watches one folder for
   11.4 s,  7.3 s: Issues for all your repositories go in that folder. Tell Cla
   18.7 s,  4.6 s: The poller picks one up, and opens a Claude tab to solve it.
   23.3 s,  5.0 s: Close the tab, and the next issue starts by itself.
   28.3 s,  6.5 s: It watches GitHub too. When your review is requested, Claude
   34.8 s,  4.3 s: The review waits for you. Nothing is posted until you say so
   39.1 s,  8.0 s: tos chief comes with termos. Free and open source, for Linux
…/termos/dist/termos-chief-reel.mp4: 7.7 MB, 47.1 s, 1080x1920
```

- `take.json`: 81.96 s, 2,459 frames, `"private": []`. The script printed no line about the login name.
- The picture of the name: in no frame. The best score of any frame is 0.77.
- `ffprobe`: H.264, 1080×1920, 30 frames a second, 1,413 frames; AAC; 47.100 s; 7,669,074 bytes.
- Recording and filming took 3 min 53 s.
- The tour's moments, in seconds of the recording: `start` 2.75, `poller` 4.13, `task` 12.46, `told` 16.17,
  `issue` 26.00, `issue_tab` 32.20, `solved` 45.46, `to_close` 48.46, `next_tab` 49.62, `next_solved` 62.42,
  `requested` 66.02, `review_tab` 67.87, `reviewed` 78.36, `end` 81.96.
- From those, less the second each wait adds after Claude is done: both issue files were there 8.8 s after the
  tasks were sent; the first issue was solved 12.3 s after its tab opened and the second 11.8 s after; the
  review was ready 9.5 s after its tab opened. The second issue's tab was there 1.2 s after the first one's
  tab was closed.
- Claude named the two issue files `2026-12-27-2328-widgets-export-csv-returns-nothing.md` and
  `2026-12-27-2328-widgets-report-header-line.md`, and both ended in `done/` with a `## Result` section.
- At `issue`, Claude's pane is 48 columns wide and the docs pane 32, from column 48; both are 24 rows high.

| Scene | Starts | What its frames show (one every 1.3 s) |
|---|---|---|
| 1 | 0.0 s | The whole terminal moving in to its left: three tabs, the first issue's tab in front, Claude's answer |
| 2 | 6.7 s | `tos chief start` typed; the poller's tab, its log saying "issue queue: ~/tos-issues" |
| 3 | 11.4 s | `cd tos-issues`, `tos claude`, the two tasks typed; then the docs pane beside Claude with an issue: `repo: ~/widgets`, "The report has no header line above its rows" |
| 4 | 18.7 s | The poller's log: "opened tab iss-widgets-export-csv-retur…"; that tab, Claude working, "Ran 2 tests" |
| 5 | 23.3 s | The tab closed; the log: "issue done … (its tab closed)" and "opened tab iss-widgets-report-header-li…"; the new tab with Claude at work |
| 6 | 28.3 s | The log: "new review job: acme/widgets#2", "opened tab rev-2"; that tab, Claude's review with three findings |
| 7 | 34.8 s | "I haven't posted anything to GitHub", and the camera moves out to the whole terminal |
| 8 | 39.1 s | The end card: "tos chief: Claude tabs for your issues and pull requests", the site, the repository |

Also in its frames, and not private: Claude Code's header ("Opus 5.6 · Claude Max", and "Sonnet 5.6 with low
effort · Claude Max" in the tabs the poller opens), the time of day, and the recording's temporary home folder
(`/tmp/tosdemo.…/home/…`).

#### The companion video, with `tos finder` typed (kept: `dist/termos-reel-take/`)

```
recorded 85 s into …/termos/dist/termos-reel-take
  your login name was on the screen from 13.0 to 23.8 s: the video leaves that out
    0.0 s,  4.0 s: Meet termos: the terminal workspace built for Claude Code.
    4.0 s,  3.7 s: Start Claude with one command, and ask it for a plan.
    7.8 s,  5.3 s: The plan opens right beside it, in a docs pane, rendered and
         asked+0.3 to file-0.2: 1.7 s in 2.1 s (8.9 s left out: your login name showed)
         file-0.2 to read-0.1: 8.7 s in 3.2 s (1.9 s left out: your login name showed)
   13.1 s,  4.4 s: Select a few lines, and paste them straight back into Claude
   17.5 s,  6.6 s: Open the built-in finder with one command. Step into a folde
   24.1 s,  8.1 s: Arrow down: a web page, a video, a Word file, a spreadsheet,
   32.2 s,  8.8 s: Type a slash to filter by name. Step into a preview to find
   41.0 s,  6.4 s: Codex and Antigravity work the same way. Open Code, or any o
   47.4 s,  6.5 s: termos. Free and open source, for Linux and Mac. Find the li
…/termos/dist/termos-reel.mp4: 8.9 MB, 53.9 s, 1080x1920
```

- `take.json`: 85.49 s, 2,566 frames, `"private": [[12.99, 23.81]]`.
- The picture of the name: in the frames from 13.20 to 22.27 s (score 1.00), inside the stretch left out. The
  best score of any other frame is 0.73.
- Recording and filming took 4 min 24 s.
- The finder's moments, in seconds of the recording: `to_tab` 44.66, `to_command` 46.34, `finder` (just before
  `Return`) 47.05, `opened` 48.99, `to_folder` 50.19, `to_out` 53.04.
- In the recording's frames, `tos finder` is whole at 46.9 s and the finder is drawn at 47.1 s: within two
  frames of `Return`.

**The first film of this take showed the finished command for 0.2 s.** Scene 5's first shot ran to 0.05 s after
`Return`, and by then the finder was drawn: in the video the command was whole at 18.3 s and gone at 18.5 s. The
scene's shots were changed and the take filmed again (1 min 58 s, no new recording):

| Scene 5's shots | Before | After |
|---|---|---|
| The command typed, Claude's view | `to_command-0.3` to `finder+0.05`, 1.5 s | `to_command-0.3` to `finder-0.12`, 2.1 s: 0.9 s of typing, then its last frame held 1.2 s |
| The finder opens, the camera moves out | `finder+0.05` to `finder+1.45`, 1.4 s | `finder-0.12` to `finder+0.95`, 0.9 s |
| `→` into `plans/` | 2.55 s | 2.5 s |
| `←` back out | 1.15 s | 1.1 s |

After, in the video's frames: the prompt at 17.6 s, `tos finder` whole from 18.3 to 19.5 s, the finder at
19.7 s, the whole terminal by 20.2 s, inside `plans/` with the plan rendered at 20.8 s, back out at 23.2 s. The
voice says "with one command" until 19.96 s, "Step into a folder" from 20.48 s and "and step back out" from
23.12 s (the sentence starts 0.3 s into the scene; its pauses are in the table of section 2).

- `ffprobe`, the video as filmed again: H.264, 1080×1920, 30 frames a second, 1,618 frames; AAC; 53.933 s;
  8,891,818 bytes.
- The other scenes' frames, one every 1.3 to 1.5 s, show what they showed before the change: Claude Code
  started with `tos claude` and asked for a plan, the plan in the docs pane, lines selected and pasted, each
  kind of file previewed, `/pdf` and `/croissant`, the PDF's two pages, the other agents' commands, the end
  card. The finder's three scenes run from 17.5 to 41.0 s: 23.5 s.

#### The GIF's script after the change

`scripts/demo/chief.py` records `docs/images/chief-demo.gif`. Its tour is as it was before today (pull request
first); what changed is `recorded()`, which now takes the tour to run. Run with stand-ins into a scratch file:

```
python3 scripts/demo/chief.py --stand-in --out <scratch>/chief-gif-check.gif
<scratch>/chief-gif-check.gif: 0.6 MB, 53 s (53 s recorded), 832x662
```

- 1 min 11 s; 128 frames. `docs/images/chief-demo.gif` was not made again.

## Conclusions

- **Both changes are made, and both videos are final:** `dist/termos-reel.mp4` (53.9 s) types `tos finder` in a
  new tab, and `dist/termos-chief-reel.mp4` (47.1 s) goes issues first: the poller started, two issues written
  for one repository, the first picked up and solved, its tab closed and the second started, then a pull
  request reviewed with nothing posted.
- **The finder is drawn within two frames of `Return`.** A shot that should show a typed command has to end
  before the key and hold its last frame; ending just after the key shows the next screen instead.
- **The second issue starts about a second after the first one's tab is closed,** with the real Claude Code as
  with the stand-in, so one shot holds the closing and the new tab.
- **The login name:** in no frame of the `tos chief` take. In the companion take it is on the screen for 9 s
  while Claude lists the folder, the take knows (`private`), and the video leaves that stretch out. The name
  was searched for in the recordings' frames, not in the videos': the camera scales the picture, so the
  picture of the name would not match there.
- **The GIF's script still works** with the tour it had: `chief.py` runs with stand-ins and makes a GIF of the
  same size as before.
- **Still unknown:** how the voice sits on the pictures. Claude can't hear it; the timings above are computed
  from the sentences' pauses.
