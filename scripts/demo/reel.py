#!/usr/bin/env python3
"""Makes the marketing video for Facebook Reels and YouTube Shorts: 1080×1920, about 40 s, with a voice-over.

    cargo build --release
    python3 scripts/demo/reel.py [--out dist/termos-reel.mp4] [--take DIR] [--video FILE] [--image FILE]
                                 [--voices DIR] [--voice NAME] [--tos target/release/tos]

It shows tos as a companion for Claude Code: `tos claude` writes a plan, which opens in the docs pane beside it;
lines copied from the pane go back into Claude's prompt; then the finder finds the plan and previews a web
page, a PDF, a picture and a video. A card then names the other agents it starts, and the end card the links.
Plan: docs/plans/2026-12-21-reel-and-short.md.

It records like record.py (the same sample folder, virtual display, Ghostty and key presses, see there), but
in a terminal of 80×26 cells with large text, and then films that recording with a camera: each scene shows the
pane where things happen, as wide as a phone's screen. A scene lasts as long as its sentence of the voice-over.

    ┌ Xvfb ─────────────────────────┐ 1 key presses         ┌─────────┐ 4 a sentence   ┌─────────────────┐
    │ Ghostty, 80×26, font size 30  │◀──────────────────────│ this    │───per scene───▶│ Kokoro          │
    │  └ tos: claude + docs pane,   │ 2 where each pane is  │ script  │◀──5 a sound────│ (text to speech)│
    │         a finder tab          │──(tos list-panes -j)─▶│         │    clip each   └─────────────────┘
    └──────────────┬────────────────┘                       └────┬────┘
                   │ 3 frames, 30 a second (ffmpeg x11grab)      │ 7 frames: the camera's view, the top band
                   ▼                                             ▼   and the caption (Pillow), and the sound
                raw.mkv ──6 each scene's frames, at its speed──▶ ffmpeg ──▶ termos-reel.mp4 (H.264, AAC)

--take DIR keeps the recording there (raw.mkv and take.json: the times of each moment and where the panes
were). Run again with the same --take and the video is made again from it, without recording: for changing the
words, the camera or the look.

Needs what record.py needs, and for the voice kokoro-onnx (pip) with its two files, kokoro-v1.0.onnx and
voices-v1.0.bin (from github.com/thewh1teagle/kokoro-onnx/releases, model-files-v1.0), in --voices; and Google
Chrome or Chromium, which draws the top band, the captions and the cards from reel.html.
"""

import argparse
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
import time
import wave
from dataclasses import dataclass
from functools import lru_cache
from pathlib import Path
from urllib.parse import quote

import record
from record import REPO

HERE = Path(__file__).resolve().parent
COLS, ROWS = 80, 26
FONT_SIZE = 30  # cells of 24×53 pixels in Ghostty: the terminal is 1920×1378
FPS = 30
PICTURE_WIDTH = 1200  # pixels: the width of the finder's preview in that terminal, inside its frame

W, H = 1080, 1920
# Where the terminal goes in the frame: left, top, width, height. reel.html leaves this space free: the brand row
# and the caption are above it, and below it is the part the apps cover with their own words and buttons.
WINDOW = (30, 470, 1020, 1100)
RADIUS, BORDER, BORDER_COLOUR = 26, 3, "#4a3470"
LEAD, TAIL = 0.3, 0.35  # seconds of quiet before and after each scene's sentence
FADE = 0.25  # a caption's fade in and out
CARD_FADE = 0.4  # a card's fade in, over what showed before it
END_HOLD = 1.0  # the end card stays this long after its sentence
SAMPLE_RATE = 24000  # Kokoro's


@dataclass
class Shot:
    """A stretch of the recording, and what the camera shows of it."""
    start: str  # a moment the tour named, and seconds from it: "written+0.4"
    end: str
    view: tuple  # the camera's view, in cells: (x, y, columns, rows)
    to: tuple = None  # where it moves to, if it moves
    share: float = 1.0  # its part of the scene's time, against the scene's other shots
    move: tuple = (0.0, 1.0)  # when the camera moves, as parts of the shot


@dataclass
class Scene:
    say: str  # the voice-over's sentence; the scene lasts as long
    caption: str  # shown above the terminal: `code`, *highlighted*
    shots: list  # stretches of the recording; none: the scene shows cards
    cards: tuple = ()  # (the part of the scene it shows from, its name in reel.html), the first from 0
    hold: float = 0.0  # seconds the scene stays after its sentence


def story(take):
    """The video's scenes, with the camera's views read from where the panes were (take["panes"])."""
    cell = (take["size"][0] / take["cols"], take["size"][1] / take["rows"])
    at = {(tab, q["kind"]): q for tab, ps in take["panes"].items() for q in ps if q["visible"]}

    def pane(tab, kind):
        """A pane with its frame. One taller than the window's shape is cut at the bottom, so its top rows show
        as large as they go: whole rows, so no line is cut through."""
        q = at[tab, kind]
        most = int(q["pane_columns"] * cell[0] * WINDOW[3] / WINDOW[2] / cell[1])
        return (q["pane_x"], q["pane_y"], q["pane_columns"], min(q["pane_rows"], most))

    whole = (0, 0, take["cols"], take["rows"])
    claude, docs, preview = pane("claude", "terminal"), pane("claude", "docs"), pane("finder", "preview")
    return [
        Scene("Meet termos: the terminal workspace built for Claude Code.",
              "Meet *termos*: the terminal workspace for Claude Code",
              [Shot("written+0.4", "read-0.1", whole, claude, move=(0.38, 0.9))]),
        Scene("Start Claude with one command, and ask it for a plan.",
              "Start Claude Code with `tos claude`",
              [Shot("command-0.3", "prompt", claude, share=0.35),
               Shot("prompt", "asked+0.3", claude, share=0.65)]),
        Scene("The plan opens right beside it, in a docs pane, rendered and easy to read.",
              "Its plan opens *beside it*, in the docs pane",
              # The docs pane appears when the file does: the camera waits for it, then crosses to it.
              [Shot("asked+0.3", "file-0.2", claude, share=0.4),
               Shot("file-0.2", "read-0.1", claude, docs, share=0.6, move=(0.08, 0.4))]),
        Scene("Select a few lines, and paste them straight back into Claude's prompt.",
              "Copy lines *back into the prompt*",
              [Shot("select-0.2", "copied-0.5", docs, share=0.5),
               Shot("paste-0.5", "pasted-0.2", docs, claude, share=0.5, move=(0.0, 0.3))]),
        Scene("A built-in finder finds any file and previews it: Markdown, HTML, PDF pages, pictures, even video. "
              "All without leaving your terminal.",
              "The finder previews *Markdown, HTML, PDFs, pictures, video*",
              # Each kind shows as the voice names it.
              [Shot("finder-0.4", "found-0.2", whole, preview, share=0.40, move=(0.4, 0.8)),
               Shot("html+0.2", "html_end-0.1", preview, share=0.10),
               Shot("pdf+0.1", "pdf_end-0.1", preview, share=0.12),
               Shot("picture+0.1", "picture_end-0.1", preview, share=0.08),
               Shot("video+0.1", "video_end-0.1", preview, whole, share=0.30, move=(0.5, 1.0))]),
        # tos has no `tos opencode`: the card and the sentence say so, by showing it started on its own.
        Scene("Codex and Antigravity work the same way. Open Code, or any other agent, runs in a tab.",
              "Also for *Codex*, *Antigravity* and *OpenCode*",
              [], cards=((0.0, "agents1"), (0.055, "agents2"), (0.135, "agents3"), (0.45, "agents4"))),
        Scene("termos. Free and open source, for Linux and Mac. Find the links in the caption.", "", [],
              cards=((0.0, "end"),), hold=END_HOLD),
    ]


def panes(d):
    """Where each pane is now, in cells: `tos list-panes -j`."""
    out = subprocess.run([str(d.tos), "list-panes", "-j"], env=d.env, capture_output=True, text=True, check=True)
    return json.loads(out.stdout)


def tour(d):
    """Drives tos through the video's story, naming each moment (d.mark) for the scenes to cut between.

    The folder lists index.html, the video, notes.docx, overheads.xlsx, plan.md (once Claude wrote it), README.md,
    report.pdf, sales.csv and the picture, in that order."""
    layout = {}
    d.type("tos attach")
    d.key("Return", wait=1.6)

    # Claude Code, with the docs pane.
    d.mark("command")
    d.type("tos claude")
    d.key("Return", wait=0.5)
    d.wait_screen(lambda s: "❯" in s, "Claude's prompt", timeout=30)
    time.sleep(1.2)
    d.mark("prompt")
    d.type(record.CLAUDE_PROMPT, wait=0.8)
    d.mark("asked")
    d.key("Return", wait=0)
    end = time.monotonic() + 300
    while not (d.folder / "plan.md").exists():  # the docs pane shows it at once
        if time.monotonic() > end:
            sys.exit("Claude hadn't written plan.md after 300 s")
        time.sleep(0.1)
    d.mark("file")
    d.wait_for_claude(d.folder / "plan.md")
    d.mark("written")
    time.sleep(3.0)
    layout["claude"] = panes(d)
    d.mark("read")

    # A few of the plan's lines, from the docs pane into Claude's prompt.
    d.key("ctrl+p", gap=0.3, wait=0)
    d.key("Right", "Escape", wait=0.8)
    steps = record.lines_to_first_step(d.screen())
    d.mark("select")
    d.key("V", wait=0.4)
    d.key(*["j"] * steps, gap=0.18, wait=0.5)
    d.key("y", wait=1.4)
    d.mark("copied")
    d.key("ctrl+p", gap=0.3, wait=0)
    d.key("Left", "Escape", wait=0.6)
    d.mark("paste")
    # Claude folds a paste of several lines into "[Pasted text #1 +5 lines]"; the same paste again unfolds it.
    d.key("ctrl+shift+v", wait=1.6)
    d.key("ctrl+shift+v", wait=2.4)
    d.mark("pasted")

    # The finder, in a new tab: `/` finds the plan, then the web page, a PDF's page, the picture and the video.
    d.key("ctrl+t", gap=0.3, wait=0)
    d.key("f", wait=1.8)
    layout["finder"] = panes(d)
    d.mark("finder")
    d.type("/plan", wait=0.6)
    d.key("Return", wait=0.3)
    time.sleep(2.4)
    d.mark("found")
    d.key("Escape", wait=1.0)  # the filter clears, and the first file is selected: index.html, shown as text
    d.mark("html")
    time.sleep(2.4)
    d.mark("html_end")

    d.key(*["Down"] * 6, gap=0.1, wait=1.0)  # report.pdf
    d.key("Right", wait=0.3)
    d.key("t", wait=1.8)  # its pages, as images
    d.mark("pdf")
    time.sleep(2.2)
    d.mark("pdf_end")
    d.key("t", wait=0.4)
    d.key("Left", wait=0.2)

    d.key(*["Down"] * 2, gap=0.1, wait=1.4)  # the picture
    d.mark("picture")
    time.sleep(2.4)
    d.mark("picture_end")

    d.key(*["Up"] * 7, gap=0.1, wait=1.6)  # the video
    d.mark("video")
    time.sleep(2.6)
    d.mark("video_end")
    return layout


def large_picture(source, out):
    """`source`, a picture or a video (its frame from 10% in), as a PNG at least PICTURE_WIDTH pixels wide: the
    finder shows a picture at its own size when it fits, and a small one would leave most of the preview empty."""
    probe = subprocess.run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
                            "stream=width:format=duration", "-of", "json", str(source)],
                           capture_output=True, text=True, check=True)
    probe = json.loads(probe.stdout)
    seek = []
    if source.suffix.lower() not in (".png", ".jpg", ".jpeg", ".webp", ".gif"):
        seek = ["-ss", f"{float(probe['format'].get('duration', 0)) * 0.1:.2f}"]
    scale = [] if probe["streams"][0]["width"] >= PICTURE_WIDTH else ["-vf", f"scale={PICTURE_WIDTH}:-2:flags=lanczos"]
    subprocess.run(["ffmpeg", "-v", "error", "-y", *seek, "-i", str(source), "-frames:v", "1", *scale, str(out)],
                   check=True)
    return out


def record_take(args, take):
    """Records the tour into `take`: raw.mkv and take.json."""
    take.mkdir(parents=True, exist_ok=True)
    extra = []
    for flag, given in (("--video", args.video), ("--image", args.image)):
        if given:
            given = Path(given).expanduser().resolve()
            if not given.is_file():
                sys.exit(f"{given}: no such file")
            extra += [flag, str(large_picture(given, take / "picture.png") if flag == "--image" else given)]
    tos = Path(args.tos).resolve()
    if not tos.is_file():
        sys.exit(f"{tos} not found; run cargo build --release first")
    for prog in ("Xvfb", "xdotool", "ffmpeg", "soffice", "ghostty", "dbus-run-session", "claude"):
        if not shutil.which(prog):
            sys.exit(f"{prog} is needed")
    with record.recording(tos, cols=COLS, rows=ROWS, font_size=FONT_SIZE, fps=FPS, screen="2000x1440",
                          extra=extra) as d:
        layout = tour(d)
        d.stop()
        shutil.copy(d.raw, take / "raw.mkv")
        (take / "take.json").write_text(json.dumps({
            "size": d.size, "cols": COLS, "rows": ROWS, "fps": FPS, "length": d.length,
            "marks": d.marks, "panes": layout,
        }, indent=1))
    print(f"recorded {d.length:.0f} s into {take}")


def speak(lines, voices, voice, cache):
    """One sound clip for each line, as float arrays at SAMPLE_RATE: Kokoro's reading in `voice`, evened out in
    loudness. Clips are kept in `cache` by their text, so only changed lines are read again."""
    import numpy as np

    cache.mkdir(parents=True, exist_ok=True)
    kokoro = None
    clips = []
    for text in lines:
        path = cache / f"{hashlib.sha1(f'{voice}|{text}'.encode()).hexdigest()[:12]}.wav"
        if not path.is_file():
            if kokoro is None:
                model, pack = voices / "kokoro-v1.0.onnx", voices / "voices-v1.0.bin"
                if not (model.is_file() and pack.is_file()):
                    sys.exit(f"Kokoro's files, {model.name} and {pack.name}, aren't in {voices}; give --voices")
                from kokoro_onnx import Kokoro
                kokoro = Kokoro(str(model), str(pack))
            samples, rate = kokoro.create(text, voice=voice, speed=1.0, lang="en-us")
            if rate != SAMPLE_RATE:
                sys.exit(f"Kokoro gave {rate} samples a second, not {SAMPLE_RATE}")
            with wave.open(str(path), "wb") as f:
                f.setnchannels(1)
                f.setsampwidth(2)
                f.setframerate(rate)
                f.writeframes((np.clip(samples, -1, 1) * 32767).astype(np.int16).tobytes())
        with wave.open(str(path), "rb") as f:
            clip = np.frombuffer(f.readframes(f.getnframes()), np.int16).astype(np.float32) / 32767
        loud = clip[np.abs(clip) > 0.02]
        clip = clip * (0.11 / max(float(np.sqrt(np.mean(loud ** 2))), 1e-4))
        clips.append(np.clip(clip, -0.98, 0.98))
    return clips


def find_chrome():
    for name in ("google-chrome", "google-chrome-stable", "chromium", "chromium-browser"):
        path = shutil.which(name)
        if path:
            return path
    sys.exit("Google Chrome or Chromium is needed, to draw the captions and the end card")


def stills(scenes, work):
    """The pictures that don't move, drawn by Chrome from reel.html, by (card, caption): ("", "") is the
    background, ("", a caption) the background with that caption, and (a card, a caption) that card too."""
    from PIL import Image

    work.mkdir(parents=True, exist_ok=True)
    shutil.copy(REPO / "site/logo.svg", work / "logo.svg")
    shutil.copy(HERE / "reel.html", work / "reel.html")
    chrome = find_chrome()
    wanted = [("", "")]
    for scene in scenes:
        wanted += [(card, scene.caption) for _, card in scene.cards] or [("", scene.caption)]
    made = {}
    for i, (card, caption) in enumerate(dict.fromkeys(wanted)):
        png = work / f"still{i}.png"
        subprocess.run(
            [chrome, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
             "--virtual-time-budget=3000", f"--window-size={W},{H}", f"--screenshot={png}",
             (work / "reel.html").as_uri() + "#" + quote(f"{card}|{caption}")],
            check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=120)
        image = Image.open(png).convert("RGB")
        if image.size != (W, H):
            sys.exit(f"Chrome made a {image.size[0]}×{image.size[1]} picture, not {W}×{H}")
        made[card, caption] = image
    return made


def when(take, moment):
    """The second of the recording that "name", "name+0.4" or "name-0.2" means."""
    name, offset = re.fullmatch(r"(\w+?)([+-][\d.]+)?", moment).groups()
    return take["marks"][name] + float(offset or 0)


def footage(raw, size, start, end, count):
    """`count` frames of the recording from `start` to `end` seconds, evenly: sped up to fit, or, if the stretch
    is shorter than that, at its own speed with its last frame held."""
    from PIL import Image

    span = max(end - start, 1 / FPS)
    play = max(1, min(count, round(span * FPS)))
    ffmpeg = subprocess.Popen(
        ["ffmpeg", "-v", "error", "-ss", f"{start:.3f}", "-t", f"{span:.3f}", "-i", str(raw),
         "-vf", f"setpts=(PTS-STARTPTS)*{play / FPS / span:.6f},fps={FPS}", "-frames:v", str(play),
         "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
        stdout=subprocess.PIPE)
    frame, given = None, 0
    try:
        while given < play:
            data = ffmpeg.stdout.read(size[0] * size[1] * 3)
            if len(data) < size[0] * size[1] * 3:
                break
            frame = Image.frombuffer("RGB", size, data)
            yield frame
            given += 1
    finally:
        ffmpeg.stdout.close()
        ffmpeg.wait()
    if frame is None:
        sys.exit(f"no frames of the recording between {start:.1f} and {end:.1f} s")
    for _ in range(count - given):
        yield frame


@lru_cache(maxsize=64)
def rounded(width, height, radius):
    """A mask for a rectangle with round corners, smooth at the edges."""
    from PIL import Image, ImageDraw

    big = Image.new("L", (width * 3, height * 3), 0)
    ImageDraw.Draw(big).rounded_rectangle((0, 0, width * 3 - 1, height * 3 - 1), radius=radius * 3, fill=255)
    return big.resize((width, height), Image.LANCZOS)


def camera(shot, part):
    """The camera's view `part` of the way through the shot (0 to 1): still, or easing from `view` to `to`."""
    if shot.to is None:
        return shot.view
    a, b = shot.move
    p = min(1.0, max(0.0, (part - a) / (b - a)))
    p = p * p * (3 - 2 * p)
    return tuple(v + (t - v) * p for v, t in zip(shot.view, shot.to))


def draw(background, frame, view, cell):
    """The frame of the video: the camera's `view` of the recording's `frame`, as large as fits WINDOW, with
    round corners and a border, on `background`."""
    from PIL import Image

    x, y, columns, rows = view
    left, top, width, height = WINDOW
    wide, tall = columns * cell[0], rows * cell[1]
    scale = min(width / wide, height / tall)
    w, h = round(wide * scale), round(tall * scale)
    shown = frame.resize((w, h), Image.LANCZOS, box=(x * cell[0], y * cell[1], x * cell[0] + wide, y * cell[1] + tall))
    left, top = left + (width - w) // 2, top + (height - h) // 2
    canvas = background.copy()
    b = BORDER
    canvas.paste(BORDER_COLOUR, (left - b, top - b, left + w + b, top + h + b), rounded(w + 2 * b, h + 2 * b, RADIUS + b))
    canvas.paste(shown, (left, top), rounded(w, h, RADIUS))
    return canvas


def film(take_dir, take, scenes, clips, pictures, out):
    """Writes the video: each scene's shots through the camera (or its cards), under its caption, with its
    sentence."""
    import numpy as np
    from PIL import Image

    base = pictures["", ""]
    cell = (take["size"][0] / take["cols"], take["size"][1] / take["rows"])
    size = tuple(take["size"])
    lengths = [round((LEAD + len(clip) / SAMPLE_RATE + TAIL + scene.hold) * FPS) for scene, clip in zip(scenes, clips)]

    # The sound: each sentence starts LEAD seconds into its scene.
    track = np.zeros(round(sum(lengths) / FPS * SAMPLE_RATE) + SAMPLE_RATE // 10, np.float32)
    first = 0
    for clip, length in zip(clips, lengths):
        at = round((first / FPS + LEAD) * SAMPLE_RATE)
        track[at:at + len(clip)] += clip
        first += length
    sound = take_dir / "voice.wav"
    with wave.open(str(sound), "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(SAMPLE_RATE)
        f.writeframes((np.clip(track, -1, 1) * 32767).astype(np.int16).tobytes())

    out.parent.mkdir(parents=True, exist_ok=True)
    encoder = subprocess.Popen(
        ["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(FPS),
         "-i", "-", "-i", str(sound),
         # HD video's colours (BT.709), said in the file too, so players don't guess.
         "-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
         "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
         "-c:v", "libx264", "-preset", "slow", "-crf", "17", "-profile:v", "high",
         "-af", "loudnorm=I=-15:TP=-1.5:LRA=11", "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-ac", "2",
         "-t", f"{sum(lengths) / FPS:.3f}", "-movflags", "+faststart", str(out)],
        stdin=subprocess.PIPE)
    last, first = None, 0
    for scene, length in zip(scenes, lengths):
        print(f"  {first / FPS:5.1f} s, {length / FPS:4.1f} s: {scene.say[:60]}")
        if not scene.shots:  # cards, each fading in over what showed before it
            starts = [round(part * length) for part, _ in scene.cards]
            under, current = last, None
            for i in range(length):
                n = sum(start <= i for start in starts) - 1
                if n != current:
                    under, current = last, n
                card = pictures[scene.cards[n][1], scene.caption]
                shown = min(1.0, (i - starts[n] + 1) / (CARD_FADE * FPS))
                last = card if shown >= 1 or under is None else Image.blend(under, card, shown)
                encoder.stdin.write(last.tobytes())
            first += length
            continue
        picture = pictures["", scene.caption]
        total = sum(shot.share for shot in scene.shots)
        done = so_far = 0
        for shot in scene.shots:
            so_far += shot.share
            count = round(length * so_far / total) - done
            start, end = when(take, shot.start), when(take, shot.end)
            print(f"         {shot.start} to {shot.end}: {end - start:.1f} s in {count / FPS:.1f} s")
            for i, frame in enumerate(footage(take_dir / "raw.mkv", size, start, end, count)):
                # The caption fades in as the scene starts and out as it ends.
                shown = min(1.0, (done + i + 1) / (FADE * FPS), (length - done - i) / (FADE * FPS))
                background = picture if shown >= 1 else Image.blend(base, picture, shown)
                last = draw(background, frame, camera(shot, i / max(count - 1, 1)), cell)
                encoder.stdin.write(last.tobytes())
            done += count
        first += length
    encoder.stdin.close()
    if encoder.wait():
        sys.exit("ffmpeg couldn't write the video")
    print(f"{out}: {out.stat().st_size / 1e6:.1f} MB, {sum(lengths) / FPS:.1f} s, {W}x{H}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--tos", default=str(REPO / "target/release/tos"))
    ap.add_argument("--out", default=str(REPO / "dist/termos-reel.mp4"), help="the video to write (.mp4)")
    ap.add_argument("--take", help="a folder for the recording: recorded into it if it has none yet, and the video "
                                   "is made from it (default: a temporary folder, recorded each time)")
    ap.add_argument("--video", help="a video for the finder to show instead of the made-up one")
    ap.add_argument("--image", help="a picture, or a video's frame from 10%% in, instead of the made-up one")
    ap.add_argument("--voices", default="~/jieeostocks/voices",
                    help="the folder with Kokoro's kokoro-v1.0.onnx and voices-v1.0.bin (default: %(default)s)")
    ap.add_argument("--voice", default="af_heart", help="Kokoro's voice (default: %(default)s)")
    args = ap.parse_args()
    out = Path(args.out).expanduser().resolve()
    if out.suffix != ".mp4":
        sys.exit(f"{out}: the name must end in .mp4")
    temporary = None if args.take else tempfile.mkdtemp(prefix="tosreel.", dir="/tmp")
    take_dir = Path(args.take or temporary).expanduser().resolve()
    try:
        if not (take_dir / "take.json").is_file():
            record_take(args, take_dir)
        take = json.loads((take_dir / "take.json").read_text())
        scenes = story(take)
        clips = speak([scene.say for scene in scenes], Path(args.voices).expanduser(), args.voice, take_dir / "voice")
        pictures = stills(scenes, take_dir / "stills")
        film(take_dir, take, scenes, clips, pictures, out)
    finally:
        if temporary:
            shutil.rmtree(temporary, ignore_errors=True)


if __name__ == "__main__":
    main()
