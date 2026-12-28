# Finding: drawing a video's frames with Chrome, and the diagram video's voice and takes

**Date:** 2026-12-28 · **Plan:** [a third marketing video, which explains termos with diagrams](../plans/2026-12-28-diagram-reel.md)

*Added 2026-12-29:* this is the first version of the video, an overview of all of termos. The user asked for
another, about `tos chief` only, which replaced it: [its finding](2026-12-29-diagram-reel-kitchen.md). What is
here about Chrome drawing the frames, and about `reel.css` and `reel.py`, holds for both.

## Question

The user asked for a promo video that explains termos with diagrams, not with the terminal on screen. Four
facts decided how it is made:

1. **Can one headless Chrome draw the frames one after another, fast enough, without a new dependency?** If
   so, the diagrams can be SVG in a page. If not, they are drawn with Pillow, or Chrome is started once for
   each frame.
2. **How long is each sentence of the voice-over, and where are its pauses?** They set the video's length and
   when each step of a diagram has to show.
3. **Does moving the shared look into `reel.css`, and the voice's track and the ffmpeg command into functions,
   change the two videos that exist?** `reel.py` and `chief_reel.py` make them.
4. **Does the finished video come out right:** its length and size, the voice where the timetable puts it,
   and the pictures.

## Method

The user's Linux machine (Linux 6.8.0-155-generic x86_64, 16 cores), Google Chrome 158.0.8127.107, ffmpeg
6.1.1, Python 3.12 with Pillow 12.3.0, numpy 2.4.6 and kokoro-onnx (voice `af_heart`).

```bash
# 1. A page with one function, show(t), that moves a square. Chrome started with --headless=new
#    --remote-debugging-pipe; over the pipe, for 60 frames: Runtime.evaluate("show(t)"), then
#    Page.captureScreenshot (PNG, 1080×1920). Timed, and the first and last pictures' pixels read.
# 2. reel.speak() for each sentence; a pause is 80 ms or more whose level (peak over 20 ms) is under 0.012
python3 scripts/demo/diagram_reel.py --pauses --look <scratch>/look
# 3. both videos made again from copies of their kept recordings, after the change to reel.py and reel.html
python3 scripts/demo/reel.py --take <scratch>/reel-take --out <scratch>/reel-check.mp4
python3 scripts/demo/chief_reel.py --take <scratch>/chief-take --out <scratch>/chief-check.mp4
ffmpeg -i <video> -map 0:v -c copy -f md5 -     # and -map 0:a, for the old and the new file of each
# 4. the video
python3 scripts/demo/diagram_reel.py
ffprobe -show_entries format=duration,size:stream=codec_name,width,height,r_frame_rate,nb_frames <video>
sha256sum dist/termos-reel.mp4 dist/termos-chief-reel.mp4      # before the work, and after
```

## Results

**1. Chrome over its DevTools pipe.**

| | |
|---|---|
| 60 frames of 1080×1920, `show(t)` then a PNG screenshot each | 5.96 s: 0.1 s a frame |
| The picture after `show(t)` | shows the state for `t`: the square is at its first place in frame 0 and its last in frame 59 |
| What it needs | Python's standard library only (`os.pipe`, `subprocess`, `json`, `base64`). The modules `websockets` and `playwright` are not installed |
| A trap | A pipe's end can itself be file descriptor 3 or 4. `dup2(3, 3)` does nothing and leaves the descriptor closed when Chrome starts, and Chrome exits at once ("Broken pipe"). Copying both ends to descriptors above 4 first fixes it |
| The font | `fc-match "JetBrains Mono"` gives Noto Sans: JetBrains Mono, first in `reel.css`'s list, is not installed. Chrome uses the next, DejaVu Sans Mono, as it has in the two videos that exist |

**2. The voice.** Each sentence's length, and its pauses, counted from the sentence's start:

| Scene | Sentence | Length | Pauses |
|---|---|---|---|
| `windows` | "Claude Code works in your terminal. Its plans, your files and your pull requests don't." | 5.08 s | 1.58 to 2.06, 2.84 to 3.00 |
| | "termos brings them all into one terminal." | 2.33 s | 0.52 to 0.60 |
| `docs` | "Start Claude with one command." | 1.62 s | none |
| | "When it writes a plan, it opens right beside it, in a docs pane." | 3.58 s | 0.94 to 1.20, 2.40 to 2.56 |
| | "Copy a few lines straight back into the prompt." | 2.45 s | none |
| `finder` | "The finder previews your files in the terminal: Markdown, PDF pages, pictures, video, spreadsheets." | 6.55 s | 2.16 to 2.66, 3.28 to 3.52, 4.62 to 4.76 |
| `sessions` | "It all runs in a background session." | 1.96 s | none |
| | "Close the window, and Claude keeps working." | 2.18 s | 0.82 to 0.96 |
| | "One command brings you back." | 1.51 s | none |
| `chief` | "tos chief watches GitHub and a folder of issues, and opens a Claude tab for each one." | 5.21 s | 1.72 to 1.84, 2.98 to 3.34 |
| | "Nothing is posted until you say so." | 2.35 s | 1.12 to 1.28 |
| `end` | "termos. Free and open source, for Linux and Mac. Find the links in the caption." | 4.84 s | 0.58 to 0.70, 3.04 to 3.44 |

Speech in all: 39.7 s. In the finder's sentence the last three kinds have no pause of 80 ms between them; the
level over 20 ms steps shows where each word starts: "pictures" at 4.76 s, "video" at 5.30 s (a dip from 5.26
to 5.32), "spreadsheets" at 5.90 s (silence from 5.88 to 5.90).

**3. The two videos that exist, made again after the change.**

| Video | Video stream's MD5, old and new | Sound stream's MD5, old and new | Size, old and new |
|---|---|---|---|
| `termos-reel.mp4` | `997fa584376365c60aee9d2317f12df3`, the same | `10ac3a53961310c1c7aa9bd57b9251eb`, the same | 8,891,818 bytes, the same |
| `termos-chief-reel.mp4` | `a76db2936867a08453304cd0add43325`, the same | `b04519433cc8252756e84026049dfe95`, the same | 7,669,074 bytes, the same |

The files in `dist/` themselves were not written: their SHA-256 before and after the work are the same,
`654336d9…d867e20` (`termos-reel.mp4`) and `d41169b1…875a43762` (`termos-chief-reel.mp4`).

**4. The video.**

```
/home/hugegene/termos/dist/termos-diagram-reel.mp4: 4.2 MB, 49.6 s, 1080x1920
codec_name=h264  width=1080  height=1920  pix_fmt=yuv420p  r_frame_rate=30/1  nb_frames=1487
codec_name=aac
duration=49.567000  size=4157148
real    2m7.244s          (the 12 sentences were already read; 1,487 frames)
```

| Scene | Starts | Lasts |
|---|---|---|
| `windows` | 0.0 s | 8.9 s |
| `docs` | 8.9 s | 9.4 s |
| `finder` | 18.3 s | 7.8 s |
| `sessions` | 26.1 s | 7.8 s |
| `chief` | 33.9 s | 9.2 s |
| `end` | 43.1 s | 6.5 s |

- **The voice is where the timetable puts it.** In the video's sound, each of the 12 sentences has silence in
  the 0.2 s before its start (peak 0.000), sound in its first quarter second (peak 0.55 to 0.60) and silence
  after its end.
- **The pictures:** 100 pictures, one every half second (`--look`), and 12 frames taken from the video itself,
  were looked at. Two things were wrong in the first pictures and are fixed:
  - In the finder's scene a preview was still fading out while the next one faded in, so two showed at once
    for 0.3 s. Each preview is now gone 0.12 s before the next one comes.
  - The fourth arrow of the docs pane's scene ran through its own words. The arc is higher now, with the
    words under its number, inside the arc.

## Conclusions

- **The frames are drawn by Chrome,** from one page, at 0.1 s a frame; the whole video is made in about two
  minutes with nothing recorded. `diagram_reel.py` does it with the standard library.
- **The video is 49.6 s,** not the 47 s the plan first estimated: each scene holds its last picture for 0.4 to
  0.8 s after its sentence, so that the last step of a diagram can be seen.
- **The steps of each diagram are set to the pauses above.** After a sentence changes, `--pauses` prints its
  pauses, and the times in `diagram_reel.html` are set again.
- **The two videos that exist come out the same** after `reel.css` and the two new functions in `reel.py`.
- **Not checked:** the sound itself. Claude can't hear the video: how Kokoro says "tos chief" and "termos"
  here is as in the other two videos, which say both, but the new sentences have not been heard. The pictures
  were looked at as stills, not watched moving.
