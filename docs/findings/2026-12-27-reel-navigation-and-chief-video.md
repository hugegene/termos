# Finding: the two marketing videos: the finder's navigation, and `tos chief`

**Date:** 2026-12-27 · **Plans:** [the marketing video](../plans/2026-12-21-reel-and-short.md), its section
"Changed 2026-12-27", and [the video of `tos chief`](../plans/2026-12-27-chief-reel.md) · **Earlier:**
[recording and filming the video](2026-12-21-reel-recording.md),
[HTML and the other agents](2026-12-22-reel-html-and-agents.md)

## Question

The user asked for more of the finder's navigation in `dist/termos-reel.mp4`, for `tos chief` on video, and
for a suggestion of one video or two. These facts decided the plans:

1. **How long is each new sentence of the voice-over, and where are its pauses?** The length of each video,
   and so the choice between one video and two, follows from the sentences. The pauses say when each key press
   has to show.
2. **How soon after its key does each finder preview appear?** If previews take long, the walk down the files
   can't keep step with the voice without cutting the waits out.
3. **Does the whole finder read at a phone's width?** Navigation needs the list and the preview on screen
   together, 80 columns in 1020 pixels.
4. **What does `tos chief`'s tour look like in the video's terminal, 80×26 cells?** The camera's views depend
   on where the tabs and the log lines are.
5. **Do the takes with Claude Code come out right,** and does anything of the user's show?

## Method

The user's Linux machine (Linux 6.8.0-155-generic x86_64), `target/release/tos` 0.4.23, Ghostty on Xvfb, ffmpeg
6.1.1, Python 3.12.3 with Pillow 12.3.0 and kokoro-onnx, Claude Code 2.1.358.

```bash
# 1. the voice: kokoro.create(sentence, voice="af_heart"); the pauses are stretches of 100 ms or more
#    whose loudness (RMS over 20 ms) is under 0.012
# 2. a trial of the finder's part without Claude Code: record.recording(use_claude=False) at 80×26 cells and
#    font size 30, the plan written by the script, then reel.finder_tour(). Frames of raw.mkv compared one
#    with the next (grey, 480×344, a pixel differing by more than 40): the first and last change after each
#    named moment
# 3. frames of that trial scaled to 1020 pixels wide, and the three finder scenes filmed from it
# 4. the tour of tos chief with stand-ins, in the video's terminal
python3 scripts/demo/chief_reel.py --stand-in --take <scratch>/chief-trial1 --out <scratch>/chief-trial1.mp4
# 5. the takes
python3 scripts/demo/reel.py --take dist/termos-reel-take \
    --video ~/ghibli-video/output/full_v5_depth8/babyplayful_ghibli.mp4 --image ~/ghibli-video/output/t2v/flying_baby.mp4
python3 scripts/demo/chief_reel.py --take dist/termos-chief-reel-take
ffprobe -show_entries format=duration,size:stream=codec_name,width,height,r_frame_rate <video>
# looking at a video: a frame every 1.5 s or so, tiled into sheets
ffmpeg -i <video> -vf "fps=1/1.5,scale=360:-2" f_%02d.png
# looking for the login name in every frame of a take (OpenCV 5.0.0): `word` is the picture of the name,
# 189×41 pixels, cut from a frame of the first take where it showed; a frame has the name when the score
# is 0.9 or more
score = cv2.matchTemplate(grey_frame, word, cv2.TM_CCOEFF_NORMED).max()
# chief.py's own animation, after its main() was rewritten around recorded()
python3 scripts/demo/chief.py --stand-in --out <scratch>/chief-gif-trial.gif
```

## Results

### 1. The voice (Kokoro, `af_heart`)

| Sentence | Seconds | Speech, between the pauses (seconds into the sentence) |
|---|---|---|
| "Open the built-in finder. Step into a folder, there's the plan, and step back out." | 4.82 | 0.02–1.30 · 1.74–2.74 · 2.94–4.08 · 4.20–4.82 |
| "Arrow down: a web page, a video, a Word file, a spreadsheet, a PDF, a picture. Each one previewed as you pass." | 7.47 | 0.02–0.74 · 1.00–3.02 · 3.24–5.28 · 5.84–7.46 |
| "Type a slash to filter by name. Step into a preview to find a word, or turn a PDF's pages. All without leaving your terminal." | 8.11 | 0.02–1.90 · 2.36–4.12 · 4.32–6.04 · 6.50–8.00 |
| "Meet tos chief. It hands your pull requests and your tasks to Claude Code, each in a tab of its own." | 5.99 | 0.02–0.22 · 0.32–0.90 · 1.42–4.38 · 4.70–5.98 |
| "Start it with one command. Its poller asks GitHub which pull requests need you." | 4.52 | 0.04–1.24 · 1.68–4.42 |
| "When your review is requested, it opens a tab, and Claude reviews the pull request in your clone." | 5.53 | 0.04–1.44 · 1.84–2.84 · 3.14–5.52 |
| "The review waits for you. Nothing is posted until you say so." | 3.63 | 0.02–1.14 · 1.50–3.52 |
| "It works through your tasks too. Tell Claude a task, and it writes it down as an issue." | 4.67 | 0.02–1.44 · 1.92–2.88 · 3.10–4.66 |
| "The poller finds the issue, and opens another Claude tab to solve it." | 3.93 | 0.04–1.40 · 1.74–3.74 |
| "Close the tab, and the next issue starts." | 2.30 | 0.02–0.80 · 1.02–2.20 |
| "tos chief comes with termos. Free and open source, for Linux and Mac. Find the links in the caption." | 6.34 | 0.02–0.58 · 0.68–1.70 · 2.10–4.38 · 4.94–6.32 |

- The three finder sentences take 20.40 s, and 22.35 s as scenes (each scene adds 0.65 s of quiet). The one
  finder scene of the posted version is 10.66 s long.
- The eight `tos chief` sentences take 36.91 s, and 43.1 s as scenes, with the end card's extra second.
- Phonemes: "tos chief" is `tˈɑːs tʃˈiːf` ("toss chief"), "slash" `slˈæʃ`, "PDF's pages"
  `pˌiːdˌiːˈɛfs pˈeɪdʒᵻz`, "GitHub" `ɡˈɪt hˈʌb`, "pull requests" `pˈʊl ɹᵻkwˈɛsts`.

### 2. How soon each preview appears (the trial without Claude Code, 42.0 s recorded)

The moment is named just before the key is pressed; pressing it (`xdotool`) takes up to about 0.15 s of the
time given here.

| Moment (the key) | First change after | Last change after |
|---|---|---|
| `finder` (`Ctrl+t`, 0.3 s later `f`) | 0.01 s | 0.44 s |
| `to_folder` (`→`, into `plans/`) | 0.03 s | 0.03 s |
| `to_out` (`←`) | 0.15 s | 0.15 s |
| `to_html` (`↓`) | 0.14 s | 0.14 s |
| `to_video` (`↓`) | 0.09 s | 0.86 s |
| `to_word` (`↓`) | 0.02 s | 0.02 s |
| `to_sheet` (`↓`) | 0.04 s | 0.04 s |
| `to_markdown` (`↓`) | 0.04 s | 0.04 s |
| `to_pdf` (`↓`) | 0.06 s | 0.06 s |
| `to_csv` (`↓`) | 0.04 s | 0.04 s |
| `to_picture` (`↓`) | 0.03 s | 0.23 s |
| `to_pages` (`t`, the PDF's page as an image) | 0.05 s | 0.18 s |
| `to_next` (`]`, the next page) | 0.14 s | 0.14 s |

In the trial's frames: the finder opens on `plans/`, the first in the list, with its one file listed in the
preview; `→` shows `online-orders.md` in the list and the plan rendered; `/pdf` leaves `report.pdf`;
`/croissants` in the preview says "match 1 of 1" (the take uses `/croissant`, which is there twice, once on
each page).

### 3. The whole finder at a phone's width

80 columns in the video's 1020-pixel window are 12.75 pixels a character; the finder's preview alone, 52
columns, is 19.6. In frames of the trial scaled to 1020 pixels wide, the file names in the list, the preview's
header and the body text of the web page and of the plan are all readable; the pictures fill the preview.

### 4. `tos chief`'s tour in 80×26 cells (stand-ins, 54.6 s recorded)

- The tab bar holds `1 tos-issues ×`, `2 tos-chief ×` and `3 * rev-2 ×` in its first 47 columns; the fourth
  tab starts there and is cut off at the session's name: `4 iss-widgets-export-butto`.
- The poller's log lines are 66 to 90 characters long, with a date and time of 21 characters first. Three of
  the six wrap at 80 columns. "opened tab rev-2: Add a discount to the total" ends at column 66.
- The tab `rev-2` appeared 2.1 s after the stand-in GitHub was told of the review, and the issue's tab 2.1 s
  after the recording reached the poller's tab.
- The camera's closer view, the left 56 columns, is 18.2 pixels a character and 1020×1046 pixels: it fills the
  window.

### 5. The takes

#### The companion video, first take (not kept): the login name showed, and the take didn't know

Recorded 84 s (2,521 frames), filmed 52.8 s. `take.json` said `"private": []`. In the video's frames, 7.5 to
9 s in (scene 3, "Its plan opens beside it"), Claude's pane showed the output of a command it had run:

```
● Bash(ls -laR . | head -60; find . -type f \( … -o -name '*.json' \) -size -20k | head -2…)
  ⎿  .:
     total 3904
     drwxrwxr-x 2 <login name> <login name>    4096 Dec…
     … +29 lines (ctrl+o to expand)
```

- Searching every frame of the recording for the picture of the name: it shows from 13.07 to 22.53 s.
- The tour's moments: `asked` (the prompt sent) at 10.90 s, `file` (the plan file is there) at 22.60 s.
- Between those two, `claude_tour()` in `reel.py` waited with `plan.exists()` every 0.1 s and did not read the
  screen. `Demo.looks` had no look in that stretch, so `private_stretches()` had nothing to go on.
- `record.shows_private()` returns `True` for such a line: the check was right, the looks were missing.

#### The companion video, second take (kept: `dist/termos-reel-take/`)

`claude_tour()` now reads the screen about once a second while it waits for the plan file.

```
recorded 84 s into /home/<login name>/termos/dist/termos-reel-take
  your login name was on the screen from 13.0 to 24.7 s: the video leaves that out
    7.8 s,  5.3 s: The plan opens right beside it, in a docs pane, rendered and
         asked+0.3 to file-0.2: 1.7 s in 2.1 s (9.7 s left out: your login name showed)
         file-0.2 to read-0.1: 8.7 s in 3.2 s (1.9 s left out: your login name showed)
dist/termos-reel.mp4: 8.9 MB, 52.8 s, 1080x1920
```

- `take.json`: 83.84 s, 2,514 frames, `"private": [[13.02, 24.67]]`.
- The picture of the name: in the frames from 13.90 to 22.87 s (score 1.00), inside the stretch left out. The
  best score of any other frame is 0.74.
- `ffprobe`: H.264, 1080×1920, 30 frames a second, 1,584 frames; AAC; 52.800 s; 8,918,160 bytes.
- Recording and filming took 4 min 36 s.

| Scene | Starts | What its frames show |
|---|---|---|
| 1 | 0.0 s | The whole terminal, Claude done and the plan in the docs pane; the camera moves in to Claude |
| 2 | 4.0 s | `tos claude` typed, Claude Code's header, the prompt typed |
| 3 | 7.8 s | Claude starts work (1.7 s); then `Write(plans/online-orders.md)`, and the camera moves to the docs pane with the plan rendered |
| 4 | 13.1 s | Lines selected in the docs pane (`j/k extend · y copy`), then pasted into Claude's prompt |
| 5 | 17.5 s | The finder on `plans/`; `→`: `online-orders.md` in the list, the plan in the preview; `←`: back out |
| 6 | 23.0 s | `↓` through `index.html`, the video's frame, `notes.docx`, `overheads.xlsx`, `README.md`, `report.pdf`, `sales.csv`, the picture; the camera moves in to the picture |
| 7 | 31.1 s | `/pdf`: the list is `report.pdf` only; in the preview, `/croissant` highlighted, "match 1 of 2"; `t`: page 1 as an image, with its chart; `]`: page 2; the camera moves back out |
| 8 | 39.9 s | The card with the other agents' commands |
| 9 | 46.3 s | The end card |

Frames looked at: one every 1.5 s of the whole video, and two a second of its first 18 s.

#### The `tos chief` video (take kept: `dist/termos-chief-reel-take/`)

- `take.json`: 85.80 s, 2,574 frames, `"private": []`. The picture of the name is in no frame (best score
  0.77).
- The tour's moments, in seconds of the recording: `requested` 9.25, `review_tab` 11.32 (the tab opened 2.1 s
  after GitHub's stand-in was told); `reviewing` 15.70 to `reviewed` 23.57 (Claude's review took 7.9 s);
  `told` 36.18 to `issue` 52.09 (15.9 s to write the issue file); `at_poller` 56.30 to `issue_tab` 58.17
  (1.9 s); `solving` 62.76 to `solved` 73.73 (11.0 s); `to_close` 77.93, `closed` 82.20.
- The panes when the issue file was written (`d.look("issue")`): Claude's terminal 48 columns, the docs pane
  32 columns from column 48, both 24 rows.
- **First film:** 43.1 s, 7,812,180 bytes. The issue file in the docs pane had 1.3 s, half of it with the
  camera still moving: too short to read.
- **Second film, from the same take,** with scene 5 lasting 1.2 s longer (`hold=1.2`) and its last shot 2.5 s:
  `ffprobe`: H.264, 1080×1920, 30 frames a second, 1,329 frames; AAC; 44.300 s; 8,167,736 bytes.
- Recording and the first filming took 3 min 51 s.

| Scene | Starts | What its frames show |
|---|---|---|
| 1 | 0.0 s | Four tabs (`1 tos-issues`, `2 tos-chief`, `3 * rev-2`, `4 * iss-widgets-export-csv…`) and Claude's summary of the fix; the camera moves in |
| 2 | 6.6 s | A shell, then the tab `2 tos-chief` and the log: "poller started as @sam…", "issue queue: ~/tos-issues…" |
| 3 | 11.8 s | The log's "new review job: acme/widgets#2…" and "opened tab rev-2…", the tab `3 rev-2`; then Claude's `gh pr view 2 --comments…` and `git status -sb; ls; cat report.py…` |
| 4 | 18.0 s | Claude's findings, "I haven't posted anything to GitHub."; the tab is now `3 * rev-2` |
| 5 | 22.2 s | `cd tos-issues`, `tos claude`, the task typed; Claude writes `todo/2026-12-27-2239-widgets-export-csv-returns-empty.md`; the docs pane: "repo: ~/widgets", "The Export button does nothing: export_csv() returns an empty string" |
| 6 | 28.8 s | The log's "opened tab iss-widgets-export-csv-retur…", the fourth tab; then Claude's change to `report.py` and "Ran 1 test" |
| 7 | 33.3 s | Claude's summary, the tab keys' hint bar, then the poller's log: "issue done: … (its tab closed)" |
| 8 | 36.3 s | The end card: "`tos chief`: Claude tabs for your pull requests and issues" |

Frames looked at: one every 1.5 s of the first film, 14 of the second around the changed scene, and 16 of the
recording while Claude worked.

#### What else of the user's shows

- Claude Code's header, in both videos: "Opus 5.6 · Claude Max", the model and the plan's name. The posted
  version showed the same.
- The time of day: "done 10:42 PM" in the companion video, and the dates in the poller's log.
- The end cards' `github.com/…/termos`, the public repository's address, on purpose.
- In the recording of `tos chief`, Claude's output names the take's own folder, `/tmp/tosdemo.be8xssh2/home/…`:
  a temporary folder, in the stretches shown sped up.

#### `chief.py`'s own animation still gets made

`python3 scripts/demo/chief.py --stand-in --out <scratch>/chief-gif-trial.gif`: 0.5 MB, 54 s (54 s recorded),
832×662 pixels, in 1 min 17 s. `docs/images/chief-demo.gif` was not made again.

## Conclusions

- **Two videos, each under a minute:** `dist/termos-reel.mp4`, 52.8 s, and `dist/termos-chief-reel.mp4`,
  44.3 s. One video with both would be about 89 s (52.8 s and the 36.3 s of `tos chief` before its end card).
- **The finder's navigation fits the voice.** Three scenes, 22.4 s, where the posted version had one of
  10.7 s. Every preview but the video's frame is on screen within 0.25 s of its key, so each key press can be
  shown as the voice names it, at the speed it was recorded.
- **The whole finder reads at a phone's width,** so navigation is filmed with the list and the preview
  together, and the camera moves in only for a picture, a found word and a PDF's page.
- **`tos chief` is filmed from the demo's own tour** at 80×26 cells, with a closer view of the left 56
  columns. The issue file needs about 2.5 s in the docs pane.
- **The login name: the check is only as good as the looks.** A wait that doesn't read the screen is a
  stretch the take knows nothing about. Every wait while Claude works now reads it about once a second, in
  `reel.py` as in `chief.py`. The check reads only the focused pane's text, so frames are still looked at; the
  search for the name's picture is a second check, and it needs a picture of the name at the recording's size.
- **Still unknown:** how the voice sounds with the pictures (Claude can't hear it; the user watches both),
  whether the search would find the name in bold or in another size, and how either video does once posted.
