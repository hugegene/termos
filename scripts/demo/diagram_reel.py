#!/usr/bin/env python3
"""Makes the marketing video that explains `tos chief` with drawings: 1080×1920, about 45 s, with a voice-over.

    python3 scripts/demo/diagram_reel.py [--out dist/termos-diagram-reel.mp4] [--look DIR] [--every SECONDS]
                                         [--work DIR] [--voices DIR] [--voice NAME]

No scene shows the tos terminal, and nothing is recorded: every picture is a drawing. The story is an analogy,
a kitchen: every order goes on one rail, the chef hands each order to a cook, and a station cooks one order at
a time. The same picture then gets termos's names: every issue goes in one folder, `tos chief` opens a
`tos claude` tab for each, and a repo has at most one tab. A second drawing adds GitHub's pull requests. Then
the end card of reel.py's video. Plan: docs/plans/2026-12-28-diagram-reel.md.

The drawings are in diagram_reel.html, one for each scene here. A scene's sentences are its beats: each is a
step of the drawing, and may change the caption. The page's elements say when they appear by beat (see there).

    ┌ this script ───────────────┐ 1 each sentence          ┌──────────────────────────────────┐
    │ STORY: the scenes, and for │─────────────────────────▶│ Kokoro (reel.speak)              │
    │ each beat its sentence and │◀──2 a sound clip each────│                                  │
    │ its caption                │                          └──────────────────────────────────┘
    │                            │ 3 the timetable, then    ┌──────────────────────────────────┐
    │ timetable(): when each     │   show(t) for each frame │ Chrome, headless, one page:      │
    │ scene, beat and caption    │─────────────────────────▶│ diagram_reel.html, with reel.css │
    │ starts and ends            │◀──4 the frame, a PNG─────│ and logo.svg beside it           │
    └────────────┬───────────────┘   (DevTools, on a pipe)  └──────────────────────────────────┘
                 │ 5 the frames, 30 a second, and voice.wav
                 ▼
              ffmpeg (reel.encode) ──▶ termos-diagram-reel.mp4 (H.264, AAC)

--look DIR writes pictures there and no video: one every --every seconds (default 0.5), named by their time,
to check the diagrams without watching. The page draws a frame from its time alone, so any frame can be made
alone.

Needs Google Chrome or Chromium, ffmpeg, and for the voice kokoro-onnx (pip) with its two files in --voices,
as reel.py does. --work keeps Kokoro's clips, so only a changed sentence is read again.
"""

import argparse
import base64
import json
import os
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import reel  # noqa: E402
from reel import FPS, H, LEAD, REPO, SAMPLE_RATE, TAIL, W  # noqa: E402

HERE = Path(__file__).resolve().parent
GAP = 0.35  # seconds of quiet between a scene's sentences
CHANGE = 0.1  # a caption gives way to the next this long before the next one's sentence


@dataclass
class Beat:
    """A sentence of the voice-over, and with it a step of its scene's diagram."""
    say: str
    caption: str = None  # shown above the diagram from this beat on: `code`, *highlighted*; none: the one before stays


@dataclass
class Scene:
    name: str  # the id of its diagram in diagram_reel.html; "end" is the end card
    beats: list
    hold: float = 0.0  # seconds the scene stays after its last sentence


# The times in diagram_reel.html are counted from each beat's start, and many are set to a word of its
# sentence: after changing a sentence, look at where its pauses are (--pauses) and set them again.
# Kokoro reads "tos chief" as "toss chief", and the folder ~/tos-issues is said as "tos issues".
STORY = [
    Scene("kitchen", [
        # The kitchen, with its own names.
        Beat("In a busy kitchen, every order goes on one rail.",
             "In a kitchen, *every order* goes on one rail"),
        Beat("The chef watches the rail, and hands each order to a cook.",
             "The chef hands *each order* to a cook"),
        Beat("Each station cooks one order at a time. When it's done, the next one starts.",
             "*One order at a time* at each station"),
        # The same picture, with termos's names.
        Beat("tos chief is that chef, for Claude Code.",
             "`tos chief` is *that chef*, for Claude Code"),
        Beat("Every issue, for all your repos, goes in one folder: tos issues.",
             "*Every issue*, for all your repos, goes in one folder"),
        Beat("That folder is the only place you write.",
             "It's the *only place* you write"),
        Beat("tos chief watches it, and opens a new Claude tab to solve each issue.",
             "A new `tos claude` tab opens for *each issue*"),
        Beat("At most one tab for each repo.",
             "At most *one tab* for each repo"),
        Beat("Close it, and the next issue starts.",
             "Close it, and *the next issue* starts"),
    ], hold=0.8),
    Scene("github", [
        Beat("tos chief watches GitHub too, for pull requests that need you.",
             "It watches *GitHub* too, for your pull requests"),
    ], hold=1.0),
    Scene("end", [Beat("tos chief comes with termos. Free and open source, for Linux and Mac. "
                       "Find the links in the caption.", "")],
          hold=reel.END_HOLD),
]


def timetable(story, clips):
    """When everything happens, in seconds from the video's start: for the page, each scene's start and end,
    its beats' starts and each caption's start and end; and for the voice's track, where each clip goes.

    A scene is LEAD seconds of quiet, its sentences with GAP between them, TAIL more and its hold, to a whole
    frame."""
    scenes, captions, placed = [], [], []
    clips = iter(clips)
    t = 0.0
    for scene in story:
        start, beats = t, []
        t += LEAD
        for i, beat in enumerate(scene.beats):
            t += GAP if i else 0
            beats.append(round(t, 3))
            if beat.caption is not None:
                # The scene's first caption comes with the scene; a later one just before its sentence.
                since = t - CHANGE if i else start
                if captions and captions[-1]["end"] is None:
                    captions[-1]["end"] = round(since, 3)
                captions.append({"text": beat.caption, "start": round(since, 3), "end": None})
            clip = next(clips)
            placed.append((t, clip))
            t += len(clip) / SAMPLE_RATE
        t = round((t + TAIL + scene.hold) * FPS) / FPS
        if captions and captions[-1]["end"] is None:
            captions[-1]["end"] = round(t, 3)
        scenes.append({"name": scene.name, "start": round(start, 3), "end": round(t, 3), "beats": beats})
    return {"scenes": scenes, "captions": [c for c in captions if c["text"]], "length": t}, placed


class Chrome:
    """A headless Chrome with one page of W×H pixels, driven by the DevTools protocol over a pipe: Chrome reads
    our messages on its file descriptor 3 and answers on 4, each a JSON text ended by a zero byte."""

    def __init__(self, url):
        self.profile = tempfile.mkdtemp(prefix="tosdiagram.", dir="/tmp")
        ours_out, theirs_in = os.pipe()[::-1]
        ours_in, theirs_out = os.pipe()

        def descriptors():
            # Copies first, above 4: a pipe's end may itself be 3 or 4, and its copy as 3 or 4 is what Chrome keeps.
            a, b = os.dup(theirs_in), os.dup(theirs_out)
            while min(a, b) < 5:
                a, b = os.dup(a), os.dup(b)
            os.dup2(a, 3)
            os.dup2(b, 4)

        self.process = subprocess.Popen(
            [reel.find_chrome(), "--headless=new", "--disable-gpu", "--hide-scrollbars",
             "--force-device-scale-factor=1", f"--window-size={W},{H}", f"--user-data-dir={self.profile}",
             "--no-first-run", "--remote-debugging-pipe", "about:blank"],
            preexec_fn=descriptors, close_fds=False, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        os.close(theirs_in)
        os.close(theirs_out)
        self.to, self.back = os.fdopen(ours_out, "wb", buffering=0), os.fdopen(ours_in, "rb", buffering=0)
        self.unread, self.sent, self.session = b"", 0, None
        page = next(t for t in self.call("Target.getTargets")["targetInfos"] if t["type"] == "page")
        self.session = self.call("Target.attachToTarget", targetId=page["targetId"], flatten=True)["sessionId"]
        self.call("Emulation.setDeviceMetricsOverride", width=W, height=H, deviceScaleFactor=1, mobile=False)
        self.call("Page.enable")
        self.call("Page.navigate", url=url)
        # Until the page, its stylesheet and its fonts are there.
        self.run("new Promise((done) => { const ready = () => document.fonts.ready.then(() => done(true)); "
                 "document.readyState === 'complete' ? ready() : addEventListener('load', ready); })")

    def call(self, method, **params):
        """Sends one command and gives its result, passing over the events Chrome sends in between."""
        self.sent += 1
        message = {"id": self.sent, "method": method, "params": params}
        if self.session:
            message["sessionId"] = self.session
        self.to.write(json.dumps(message).encode() + b"\0")
        while True:
            while b"\0" not in self.unread:
                more = self.back.read(1 << 20)
                if not more:
                    sys.exit("Chrome went away")
                self.unread += more
            answer, self.unread = self.unread.split(b"\0", 1)
            answer = json.loads(answer)
            if answer.get("id") == self.sent:
                if "error" in answer:
                    sys.exit(f"Chrome, {method}: {answer['error'].get('message')}")
                return answer["result"]

    def run(self, script):
        """Runs JavaScript in the page and gives its value; a promise is waited for."""
        result = self.call("Runtime.evaluate", expression=script, returnByValue=True, awaitPromise=True)
        if "exceptionDetails" in result:
            details = result["exceptionDetails"]
            sys.exit("diagram_reel.html: " + (details.get("exception", {}).get("description") or details["text"]))
        return result["result"].get("value")

    def picture(self):
        """The page as it is now, a PNG."""
        return base64.b64decode(self.call("Page.captureScreenshot", format="png", optimizeForSpeed=True)["data"])

    def close(self):
        self.process.terminate()
        self.process.wait()
        shutil.rmtree(self.profile, ignore_errors=True)


def page(work, table):
    """Chrome on a copy of the page in `work`, set up with the timetable."""
    work.mkdir(parents=True, exist_ok=True)
    shutil.copy(REPO / "site/logo.svg", work / "logo.svg")
    for name in ("diagram_reel.html", "reel.css"):
        shutil.copy(HERE / name, work / name)
    chrome = Chrome((work / "diagram_reel.html").as_uri())
    chrome.run(f"setup({json.dumps(table)})")
    return chrome


def frame(chrome, t):
    chrome.run(f"show({t:.5f})")
    return chrome.picture()


def look(chrome, table, folder, every):
    """Pictures of the video, one every `every` seconds, into `folder`."""
    folder.mkdir(parents=True, exist_ok=True)
    for old in folder.glob("at-*.png"):
        old.unlink()
    count = int(table["length"] / every) + 1
    for i in range(count):
        t = min(i * every, table["length"] - 1 / FPS)
        (folder / f"at-{t:06.2f}.png").write_bytes(frame(chrome, t))
    print(f"{folder}: {count} pictures, one every {every} s")


def film(chrome, table, placed, work, out):
    """Writes the video: the page's picture for each frame, with the voice."""
    sound = reel.voice_track(placed, table["length"], work / "voice.wav")
    encoder = reel.encode(out, sound, table["length"], ["-f", "image2pipe", "-c:v", "png", "-framerate", str(FPS)])
    frames = round(table["length"] * FPS)
    for i in range(frames):
        encoder.stdin.write(frame(chrome, i / FPS))
        if i % (FPS * 5) == 0:
            print(f"  {i / FPS:5.1f} s of {table['length']:.1f}", flush=True)
    encoder.stdin.close()
    if encoder.wait():
        sys.exit("ffmpeg couldn't write the video")
    print(f"{out}: {out.stat().st_size / 1e6:.1f} MB, {table['length']:.1f} s, {W}x{H}")


def pauses(clip):
    """The quiet stretches inside a clip, (start, end) in seconds: 80 ms or more under a low level."""
    import numpy as np

    step = SAMPLE_RATE // 50
    quiet = [float(np.abs(clip[i:i + step]).max()) < 0.012 for i in range(0, len(clip) - step, step)]
    found, since = [], None
    for i, q in enumerate(quiet):
        if q and since is None:
            since = i
        elif not q and since is not None:
            if since and i - since >= 4:
                found.append((since * step / SAMPLE_RATE, i * step / SAMPLE_RATE))
            since = None
    return found


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", default=str(REPO / "dist/termos-diagram-reel.mp4"),
                    help="the video to write (.mp4; default: %(default)s)")
    ap.add_argument("--look", metavar="DIR", help="write pictures of the video into this folder, and no video")
    ap.add_argument("--every", type=float, default=0.5, help="with --look: seconds between pictures (default: %(default)s)")
    ap.add_argument("--pauses", action="store_true", help="also print where each sentence's pauses are")
    ap.add_argument("--work", default=str(REPO / "dist/termos-diagram-reel-work"),
                    help="a folder for Kokoro's clips, the voice's track and the page's copy (default: %(default)s)")
    ap.add_argument("--voices", default="~/jieeostocks/voices",
                    help="the folder with Kokoro's kokoro-v1.0.onnx and voices-v1.0.bin (default: %(default)s)")
    ap.add_argument("--voice", default="af_heart", help="Kokoro's voice (default: %(default)s)")
    args = ap.parse_args()
    out = Path(args.out).expanduser().resolve()
    if out.suffix != ".mp4":
        sys.exit(f"{out}: the name must end in .mp4")
    work = Path(args.work).expanduser().resolve()

    beats = [beat for scene in STORY for beat in scene.beats]
    clips = reel.speak([beat.say for beat in beats], Path(args.voices).expanduser(), args.voice, work / "voice")
    table, placed = timetable(STORY, clips)
    for scene, times in zip(STORY, table["scenes"]):
        print(f"  {times['start']:5.1f} s, {times['end'] - times['start']:4.1f} s: {scene.name}")
        for beat, start in zip(scene.beats, times["beats"]):
            clip = clips[beats.index(beat)]
            print(f"         {start:5.2f} s, {len(clip) / SAMPLE_RATE:.2f} s: {beat.say[:70]}")
            if args.pauses:
                print("                 pauses: " + (", ".join(f"{a:.2f} to {b:.2f}" for a, b in pauses(clip)) or "none"))

    chrome = page(work / "page", table)
    try:
        if args.look:
            look(chrome, table, Path(args.look).expanduser().resolve(), args.every)
        else:
            film(chrome, table, placed, work, out)
    finally:
        chrome.close()


if __name__ == "__main__":
    main()
