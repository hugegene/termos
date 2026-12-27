# Finding: HTML and the other agents in the marketing video

**Date:** 2026-12-22 · **Plan:** [a marketing video for Facebook Reels and YouTube Shorts](../plans/2026-12-21-reel-and-short.md)
· **Earlier:** [recording and filming the video](2026-12-21-reel-recording.md)

## Question

After watching the first version the user asked for two additions: "can add html too in finder section, also
says its for codex and antigravity, opencode". What the video may say depended on facts to check:

- what the finder shows for an HTML file, and whether the sample folder has one
- whether `tos` starts Codex, Antigravity and OpenCode the way it starts Claude Code
- how Kokoro says the new words, and when in each sentence they fall, so the pictures can follow the voice
- whether the new video comes out right

## Method

The same machine and versions as [the earlier finding](2026-12-21-reel-recording.md), except Claude Code, now
2.1.354 with Opus 5.6.

```bash
grep -n -i html crates/finder-core/src/lib.rs                 # what the finder does with HTML
grep -n -i -E "codex|agy|opencode" crates/tos/src/agents.rs   # which agents tos starts
command -v codex agy opencode                                 # which are installed here
# voice: kokoro.tokenizer.phonemize(text, "en-us") and kokoro.create(text, voice="af_heart")
# when each word falls: stretches of dist/termos-reel-take/voice.wav quieter than 0.012 (RMS over 20 ms) for 80 ms or more
python3 scripts/demo/reel.py --take dist/termos-reel-take --video ~/ghibli-video/output/full_v5_depth8/babyplayful_ghibli.mp4 \
    --image ~/ghibli-video/output/t2v/flying_baby.mp4          # twice: two takes
ffmpeg -i dist/termos-reel.mp4 -af silencedetect=noise=-38dB:d=0.5,ebur128=peak=true -f null -
# the posting skills' dry runs, which post nothing, as in the earlier finding, with the new captions and tags
```

## Results

**What `tos` does:**

- **HTML:** `detect()` gives `Kind::Html` for `.html`, `.htm` and `.xhtml` (`crates/finder-core/src/lib.rs:223`),
  and the preview is the page converted to Markdown (`:282`), drawn as Markdown is. The sample folder's
  `index.html` is the first file in the list. In the recording its preview reads `index.html · html · 531 B`,
  then the title, the heading, a paragraph, "Today's bakes" with three bullets, and "Opening hours" as a table.
- **Agents:** `crates/tos/src/agents.rs` has six: Claude, Codex (`tos codex`), Antigravity (`tos agy`), Cursor
  (`tos agent`), Grok and Gemini. **There is no `tos opencode`.** `docs/cli.md` says only `tos claude` has been
  tried against the real program.
- **Installed here:** `codex` and `agy` are; `opencode` is not. None of the three was run for this finding.
- **Without a launcher** an agent still runs in a tab, and `Ctrl+t d` opens a docs pane that lists the folder's
  Markdown files and watches them for changes (`crates/tos/src/docsview.rs:1709`). It doesn't open by itself.

**Kokoro, voice `af_heart`:**

| Text | Phonemes | Seconds |
|---|---|---|
| "HTML" | `ˌeɪtʃtˌiːˌɛmˈɛl` | |
| "Codex" | `kˈoʊdɛks` | |
| "Antigravity" | `ˌæntɪɡɹˈævᵻɾi` | |
| "OpenCode" and "Open Code" | `ˈoʊpən kˈoʊd`, both | |
| "Use Codex or …" | `jˈuːs kˈoʊdɛks …`: "use" as the noun | |
| "A built-in finder finds any file and previews it: Markdown, HTML, PDF pages, pictures, even video. All without leaving your terminal." | | 10.01 |
| "Codex and Antigravity work the same way. Open Code, or any other agent, runs in a tab." | | 5.78 |

**When the words fall** (seconds into the video; the quiet stretches between them):

| Words | From | To |
|---|---|---|
| "A built-in finder finds any file and previews it:" | 17.83 | 20.46 |
| "Markdown," | 21.00 | 21.66 |
| "HTML," | 21.90 | 22.74 |
| "PDF pages," | 22.94 | 24.14 |
| "pictures," | 24.26 | 24.82 |
| "even video." | 24.92 | 25.64 |
| "All without leaving your terminal." | 26.18 | 27.70 |
| "Codex and Antigravity work the same way." | 28.48 | 30.66 |
| "Open Code," | 31.20 | 31.96 |
| "or any other agent," | 32.14 | 33.04 |
| "runs in a tab." | 33.26 | 34.08 |

**Two takes:**

| Take | Length | Frames | What Claude Code did before writing `plan.md` |
|---|---|---|---|
| 1 | 65.33 s | not counted | listed the folder and ran a command; its screen showed "Listed 1 directory · **1 failed**" in red for about 1.2 s of the video |
| 2 (kept) | 67.73 s | 2,033 (30.0 a second) | listed the folder and ran a command; nothing failed. The command's line shows the recorder's folder, `/tmp/tosdemo.6hhuv2sp/home/bakery` |

The first version's take, on 2026-12-21 with Opus 5.5, wrote the plan without reading anything first.

**The video,** `dist/termos-reel.mp4`, from take 2: 41.1 s, 8.2 MB, 1,233 frames, 1080×1920, H.264 (yuv420p,
BT.709) at 30 frames a second, AAC at 48 kHz in stereo. Loudness −15.5 LUFS, true peak −4.4 dBFS. The scenes
start at 0.0, 4.0, 7.8, 13.1, 17.5, 28.2 and 34.6 s; speech starts at 0.34, 4.37, 8.11, 13.43, 17.83, 28.49 and
34.93 s and ends at 39.64 s. Making it again from the kept take took 1 min 0 s.

In its frames: the Markdown preview shows at 21.4 s, the HTML page at 22.4 s, the PDF page at 23.5 s, the picture
at 24.6 s and the video frame at 25.4 s. The card shows `tos claude` and `tos codex` at 28.9 s, `tos agy` at
29.6 s and `opencode` with "or any other agent, in a tab beside the finder" at 31.6 s.

**The posting skills' dry runs:**

```
🧪 dry_run=true — nothing will be posted
   page    : jieeo  (id=1044741155391757)
   video   : dist/termos-reel.mp4  (7.8 MB)

🧪 dry run — nothing will be uploaded
   channel   : jieeo → Jieeo (UCYb_qEbrM_5DTf2eSUx2qtg)
   video     : dist/termos-reel.mp4  (7.8 MB, 1080x1920, 41 s → a Short)
   tags      : claude code, codex, antigravity, opencode, terminal, tmux, file manager, open source, rust
🧪 dry run OK. Re-run with --publish to upload.
```

## Conclusions

- **HTML fits the finder scene with no new keys:** clearing the `/plan` filter selects `index.html`, so the tour
  only waits there. The list of five kinds takes the voice 4.6 s, so each picture is short: the HTML page 1.1 s.
- **The video can say Codex and Antigravity "work the same way"** as the README does: `tos codex` and `tos agy`
  exist. **It can't say that of OpenCode:** there's no `tos opencode`, so the sentence and the card say it "runs
  in a tab", started as `opencode`.
- **The sentence must not start with "Use":** Kokoro reads it as the noun.
- **What Claude Code does before it writes the plan varies from take to take,** and now and then shows an error
  of its own. A take is worth a look before it's used; a second take costs about 4 minutes.
- **Not known:** how the voice sounds, as before. And whether `tos codex` and `tos agy` work with the real
  programs: nobody has run them under `tos`.
