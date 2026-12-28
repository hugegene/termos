# Finding: the kitchen version of the diagram video: its voice, its pictures and the finished file

**Date:** 2026-12-29 (the voice was first read on 2026-12-28) · **Plan:**
[a third marketing video, which explains `tos chief` with an animated analogy](../plans/2026-12-28-diagram-reel.md)
· **Before it:** [the first version's finding](2026-12-28-diagram-reel.md), which also holds how Chrome draws
the frames

## Question

The user watched the first version of the diagram video and asked for another: only `tos chief`, explained by
an analogy that is animated. The second version is a kitchen that becomes termos. Three facts decided its
timing and say whether it came out right:

1. **How long is each new sentence, and where are its pauses?** They set the video's length and when each step
   of the drawing has to show: a ticket has to drop when the voice says "every order", not a second later.
2. **Does the finished video come out right:** its length and size, the voice where the timetable puts it,
   and the pictures.
3. **Are the two videos that exist still unchanged?** `dist/termos-reel.mp4` and `dist/termos-chief-reel.mp4`.

## Method

The user's Linux machine (Linux 6.8.0-155-generic x86_64), Google Chrome 158.0.8127.107, ffmpeg 6.1.1, Python
3.12 with Pillow, numpy and kokoro-onnx (voice `af_heart`).

```bash
# 1. Each sentence's length and pauses. A pause is 80 ms or more whose level (peak over 20 ms) is under 0.012.
python3 scripts/demo/diagram_reel.py --pauses --look <scratch>/look --every 0.25
# 2. The pictures: the pictures of --look, tiled 12 to a sheet and looked at (all of the first run's, one every
#    half second; after the changes, one every quarter second of the five stretches where something travels or
#    a name changes). Then the video, and from the video itself 16 frames at full size and a frame every half
#    second (89 frames, ffmpeg -vf fps=2), tiled 30 to a sheet
python3 scripts/demo/diagram_reel.py --pauses
ffprobe -v error -show_entries format=duration,size:stream=codec_name,width,height,r_frame_rate,nb_frames,pix_fmt \
  -of default=nw=1 dist/termos-diagram-reel.mp4
for t in 0 2.2 5.6 9.2 10.6 12.3 13.3 16 20.4 24.6 27 29.6 32 34.9 36 43; do
  ffmpeg -v error -ss $t -i dist/termos-diagram-reel.mp4 -frames:v 1 <scratch>/mp4/at-$t.png; done
#    The voice against the timetable: the video's sound as mono samples at 24,000 a second (ffmpeg -ac 1
#    -ar 24000 -f f32le), and for each sentence the highest level in the 0.2 s before its start, in its first
#    0.25 s, and in the 0.2 s after its end.
# 3. Before the first run and after the last
sha256sum dist/termos-reel.mp4 dist/termos-chief-reel.mp4
```

## Results

### 1. The voice

`diagram_reel.py --pauses`, the final run. Each line of a scene is one sentence: when it starts in the video,
how long Kokoro's reading is, and the pauses inside it, counted from its own start.

```
    0.0 s, 31.3 s: kitchen
          0.30 s, 2.84 s: In a busy kitchen, every order goes on one rail.
                 pauses: 0.94 to 1.24
          3.49 s, 3.09 s: The chef watches the rail, and hands each order to a cook.
                 pauses: 1.26 to 1.54, 2.88 to 2.96
          6.93 s, 4.42 s: Each station cooks one order at a time. When it's done, the next one s
                 pauses: 1.98 to 2.46, 3.16 to 3.32
         11.70 s, 2.33 s: tos chief is that chef, for Claude Code.
                 pauses: 1.22 to 1.38
         14.37 s, 4.10 s: Every issue, for all your repos, goes in one folder: tos issues.
                 pauses: 1.72 to 1.82, 2.90 to 3.22
         18.82 s, 2.26 s: That folder is the only place you write.
                 pauses: 0.72 to 0.80
         21.43 s, 4.18 s: tos chief watches it, and opens a new Claude tab to solve each issue.
                 pauses: 1.16 to 1.54
         25.96 s, 1.90 s: At most one tab for each repo.
                 pauses: none
         28.21 s, 1.94 s: Close it, and the next issue starts.
                 pauses: 0.50 to 0.62
   31.3 s,  5.2 s: github
         31.60 s, 3.54 s: tos chief watches GitHub too, for pull requests that need you.
                 pauses: 1.72 to 2.02
   36.5 s,  8.0 s: end
         36.80 s, 6.34 s: tos chief comes with termos. Free and open source, for Linux and Mac.
                 pauses: 1.72 to 2.06, 4.50 to 4.90
```

The 11 sentences are 36.9 s of speech. The steps of the drawings were set to these pauses. Three examples, as
they are in `diagram_reel.html`:

| The voice | Its place in the sentence | The step, and its time in the page |
|---|---|---|
| "every order goes on one rail" | after the pause that ends at 1.24 s of sentence 0 | The three tickets drop at `0+1.25`, `0+1.65` and `0+2.05` |
| "When it's done," | after the pause that ends at 2.46 s of sentence 2 | The grill's order is marked "served" at `2+2.55` and its ticket goes at `2+2.95` |
| "the next one starts." | after the pause that ends at 3.32 s of sentence 2 | The waiting ticket leaves the rail for the grill at `2+3.35` |

### 2. The finished video

```
dist/termos-diagram-reel.mp4: 3.7 MB, 44.5 s, 1080x1920        made in 1 minute 9 seconds

codec_name=h264  width=1080  height=1920  pix_fmt=yuv420p  r_frame_rate=30/1  nb_frames=1335
codec_name=aac   sample_rate=48000  channels=2
duration=44.500000
size=3746796
```

The voice against the timetable, from the video's own sound (levels from 0 to 1):

```
 start   before   first quarter second   after its end
  0.30:  0.000    0.839                  0.000
  3.49:  0.000    0.835                  0.000
  6.93:  0.000    0.823                  0.000
 11.70:  0.000    0.753                  0.000
 14.37:  0.000    0.826                  0.000
 18.82:  0.000    0.839                  0.000
 21.43:  0.000    0.803                  0.000
 25.96:  0.000    0.814                  0.000
 28.21:  0.000    0.838                  0.000
 31.60:  0.000    0.839                  0.000
 36.80:  0.000    0.840                  0.000
```

**The pictures.** The first pictures showed the whole story working: tickets on the rail, tickets travelling
to the stations, the waiting ticket, the names changing, the tabs. Five things were changed after looking:

| Seen in the pictures | Changed to |
|---|---|
| The words of both arrows 3 ("hands an order", "to each cook") touched the arrows' heads | Both arrows carry only their number; their words stand once, between them, under the chef: "hands each order to a cook", then "opens a new tab for each issue" |
| The names changed from the kitchen's to termos's without drawing the eye: small words in large boxes | Each part's frame turns yellow for 0.6 s as its name changes: the chef, the rail, the waiter, the two stations, in that order |
| A ticket grew into place on the rail | It slides down from under the rail, as from a ticket printer |
| A ticket's tag was 25 pixels high, with `repo: ~/widgets` filling the ticket's width | The tag is `~/widgets`, 30 pixels high; the word "repo" stands beside the repo's own tag |
| The pull request's tag, "pull request #2", only fitted in smaller letters than the other tags | "PR #2", in the same letters |

The 16 frames taken from the video show the same pictures as `--look` at those times, and in the 89 frames,
one for every half second of the video, nothing overlaps or is missing: every ticket, name, arrow and mark is
there at the sentence it belongs to.

**Not checked:** the sound was not heard, and the video was not watched moving: Claude looked at stills. How
Kokoro says the new sentences is not checked; it reads "tos chief" as "toss chief" in the `tos chief` video
too ([its plan](../plans/2026-12-27-chief-reel.md)).

### 3. The two videos that exist

```
654336d9e769dd3ad3fd2523c42f1bade4b2f7572a26176ed4190e052d867e20  dist/termos-reel.mp4
d41169b17f202ed27837e88c443900088eed5f0ced45087b035abfa875a43762  dist/termos-chief-reel.mp4
```

The same two lines before the first run and after the last, and the same as in
[the first finding](2026-12-28-diagram-reel.md). `scripts/demo/reel.py`, `reel.html` and `reel.css` did not
change for the second version.

## Conclusions

- **The video is 44.5 seconds,** 5 seconds shorter than the first version, and under the two that exist (53.9
  and 47.1 s). No pause had to be added between sentences: each step fits inside its own sentence.
- **The voice is where the drawings expect it:** every sentence starts at its second of the timetable, with
  silence before and after.
- **The two videos that exist are unchanged.**
- **Still unknown:** how it sounds, and how it looks moving. The user watches it with sound.
