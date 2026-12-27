# Finding: recording and filming the vertical marketing video

**Date:** 2026-12-21 · **Plan:** [a marketing video for Facebook Reels and YouTube Shorts](../plans/2026-12-21-reel-and-short.md)

## Question

The plan films a landscape recording of `tos` with a camera that shows one pane at a time, 1080 pixels wide,
under a synthetic voice-over. Its design depended on facts nobody had measured:

- how large Ghostty's cells are at large font sizes, and whether a recording that large keeps 30 frames a second
- where the panes are in an 80-column terminal, and whether Claude Code and the finder look right there
- whether the recorder's clock (the times `reel.py` names) matches the recording's
- how long Kokoro's sentences are, and how it says "termos"
- whether the Jieeo Facebook Page and YouTube channel are set up for the two posting skills

## Method

On the user's Linux machine (Linux 6.8.0-155-generic x86_64, 16 cores), tos 0.4.18 (`target/release/tos`), Ghostty
on Xvfb, ffmpeg 6.1.1, Python 3.12.3 with Pillow 12.3.0 and kokoro-onnx 0.6.1, Claude Code 2.1.353.

```bash
# cell sizes: record.recording() at 80×26 cells and font sizes 10, 24, 28, 30, 32, reading the window's size
# two takes, the second with the final script:
python3 scripts/demo/reel.py --take <folder> --video ~/ghibli-video/output/full_v5_depth8/babyplayful_ghibli.mp4 \
    --image ~/ghibli-video/output/t2v/flying_baby.mp4
ffprobe -count_frames -show_entries stream=nb_read_frames <folder>/raw.mkv      # frames recorded
# clock: frames that changed (ffmpeg, grey 480×344, a pixel differing by more than 40) around four named moments
# voice: kokoro.create(sentence, voice="af_heart"), and kokoro.tokenizer.phonemize(word, "en-us")
ffmpeg -i dist/termos-reel.mp4 -af silencedetect=noise=-38dB:d=0.3,ebur128=peak=true -f null -   # the sound
# the posting skills' dry runs, which post nothing:
python3 <facebook skill>/scripts/upload_reel.py dist/termos-reel.mp4 --page jieeo --title … --caption-file …
python3 <youtube skill>/scripts/upload_video.py dist/termos-reel.mp4 --channel jieeo --title … --description-file …
```

## Results

**Ghostty's cells, 80×26 cells:**

| Font size | Window | Cell |
|---|---|---|
| 10 (the README's demos) | 640×442 | 8×17 |
| 24 | 1520×1092 | 19×42 |
| 28 | 1760×1274 | 22×49 |
| **30** (chosen) | **1920×1378** | **24×53** |
| 32 | 2080×1482 | 26×57 |

**Frame rate:** the first take ran 63.92 s and has 1,918 frames; the second 65.54 s and 1,964 frames. Both are
30.0 frames a second. `raw.mkv` is 35 MB.

**The clock:** the first frame to change after each named moment:

| Moment | Named at | Frames changed at |
|---|---|---|
| `command` (typing starts) | 3.079 s | 3.079, 3.146, 3.179 … |
| `select` (`V` pressed) | 30.096 s | 30.13 |
| `finder` | 43.015 s | 43.015, 43.049 … |

**The panes** (`tos list-panes -j`, 80×26; row 0 is the tab bar, row 25 the status bar):

| Pane | `pane_x` | `pane_y` | `pane_columns` | `pane_rows` |
|---|---|---|---|---|
| Claude Code | 0 | 1 | 48 | 24 |
| docs pane | 48 | 1 | 32 | 24 |
| finder's list | 0 | 1 | 28 | 24 |
| finder's preview | 28 | 1 | 52 | 24 |

- The docs pane opens when Claude writes `plan.md`, 7.1 s after the prompt was sent in the second take, not when
  `tos claude` starts. Until then Claude's pane is 80 columns wide.
- Claude Code, the docs pane's selection, the paste into Claude's prompt, the finder's `/plan` filter, the PDF
  page and the video frame all drew correctly.
- The picture, 832×480, showed at its own size in the top of the 1248-pixel-wide preview. Scaled to 1200 pixels
  wide before recording, it fills the preview's width (the finder then says `image · 1200×692`).

**Kokoro, voice `af_heart`:**

| Sentence | Seconds |
|---|---|
| "Meet termos: the terminal workspace built for Claude Code." | 3.39 |
| "Start Claude with one command, and ask it for a plan." | 3.07 |
| "The plan opens right beside it, in a docs pane, rendered and easy to read." | 4.69 |
| "Select a few lines, and paste them straight back into Claude's prompt." | 3.73 |
| "A built-in finder finds any file and previews it: Markdown, PDF pages, pictures, even video. All without leaving your terminal." | 8.87 |
| "termos. Free and open source, for Linux and Mac. Find the links in the caption." | 4.84 |

- Phonemes: "termos" is `tˈɜːmoʊz` ("TUR-mohz"); "PDFs" is `pˌiːdˌiːˈɛf`, with no "s", so the script says
  "PDF pages".
- Each sentence takes 2 to 5 s to make, and the clips' peaks ran from 0.44 to 0.86 before they were evened out.

**The video,** `dist/termos-reel.mp4`: 33.5 s, 7.4 MB, 1080×1920, H.264 (yuv420p, BT.709) at 30 frames a second,
AAC at 48 kHz in stereo. Loudness −15.5 LUFS, true peak −4.3 dBFS. Speech starts at 0.34, 4.37, 8.11, 13.43, 17.83
and 27.36 s and ends at 32.14 s. Recording and making it took 4 min 23 s; making it again from a kept take, 2 min 11 s.

**The posting skills' dry runs:**

```
🧪 dry_run=true — nothing will be posted
   page    : jieeo  (id=1044741155391757)
   video   : dist/termos-reel.mp4  (7.1 MB)

🧪 dry run — nothing will be uploaded
   channel   : jieeo → Jieeo (UCYb_qEbrM_5DTf2eSUx2qtg)
   video     : dist/termos-reel.mp4  (7.1 MB, 1080x1920, 34 s → a Short)
🧪 dry run OK. Re-run with --publish to upload.
```

## Conclusions

- **Font size 30 at 80×26 works:** 1920×1378 pixels at a steady 30 frames a second. Claude's pane (48 columns)
  is scaled down a little to the video's 1020-pixel window, and the docs pane (32 columns) up 1.33 times.
- **The two clocks agree to within about two frames**, so scenes can be cut at the named moments with a margin
  of a tenth of a second or two.
- **The camera has to wait for the docs pane:** it appears only when the file is written. `reel.py` names that
  moment (`file`) and crosses to the pane just after it.
- **A small picture is scaled up before recording**, or the preview looks half empty.
- **Both accounts are set up,** and YouTube will treat the video as a Short.
- **Not known:** how the voice sounds. Claude can't hear it: the lengths, the loudness and the phonemes are all
  that was checked. The areas the two apps cover with their own buttons were not measured either; the frame's
  layout keeps the caption and links in the upper two-thirds on an estimate.
