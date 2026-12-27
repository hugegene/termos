#!/usr/bin/env python3
"""Makes the still pictures of the two marketing videos, which the README shows as links to the videos on YouTube.

    dist/termos-reel.mp4        (reel.py)        ──▶ docs/images/termos-reel-poster.jpg
    dist/termos-chief-reel.mp4  (chief_reel.py)  ──▶ docs/images/termos-chief-reel-poster.jpg

A README on GitHub can't hold a YouTube player, so each video is a picture there, and a click on it opens the
video. The picture is one frame of the video's opening scene, which says what the video is, 720×1280 pixels (the
README shows it 360 wide), with a button drawn in the empty band under the terminal: a play triangle,
"Watch on YouTube" and the video's length. The button is what makes it read as a video and not as a screenshot.

Run it after making a video again:

    python3 scripts/demo/poster.py
    python3 scripts/demo/poster.py --out-dir /tmp/try      # somewhere else, to look first

A video that is posted again has a new address on YouTube: change it in README.md and site/index.html too.

It needs ffmpeg, ffprobe, Pillow and the Ubuntu font (the videos' own; DejaVu Sans if it is missing).
Plan: docs/plans/2026-12-28-videos-on-readme-and-site.md.
"""

import argparse
import io
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

REPO = Path(__file__).resolve().parents[2]
SIZE = (720, 1280)
YELLOW, DARK = "#fcc316", "#1c0f2e"  # the videos' end card: its yellow button and the words on it
# Each video, the picture made from it, and the second its frame is taken at: late in the opening scene, when the
# camera has moved in on the terminal and the opening caption is still up.
VIDEOS = [
    ("dist/termos-reel.mp4", "termos-reel-poster.jpg", 2.5),
    ("dist/termos-chief-reel.mp4", "termos-chief-reel-poster.jpg", 5.0),
]
BUTTON_CENTRE = 0.87  # of the picture's height: between the terminal, which ends by 0.80, and the waves, from 0.94
SCALE = 3  # the button is drawn this many times bigger and scaled down, for smooth edges


def run(*command):
    done = subprocess.run(command, capture_output=True)
    if done.returncode != 0:
        sys.exit(f"poster.py: {command[0]} failed: {done.stderr.decode(errors='replace').strip()}")
    return done.stdout


def font(size):
    """Ubuntu Bold, the font of the videos' captions, or DejaVu Sans Bold when it is missing."""
    for family, asked, variation in (("Ubuntu", "Ubuntu", "Bold"), ("DejaVu Sans", "DejaVu Sans:bold", None)):
        found, path = run("fc-match", "-f", "%{family[0]}|%{file}", asked).decode().split("|", 1)
        if found != family:
            continue  # fc-match answers with another font when the one asked for is missing
        loaded = ImageFont.truetype(path, size)
        if variation:  # Ubuntu is one file that holds every weight
            loaded.set_variation_by_name(variation)
        return loaded
    sys.exit("poster.py: neither the Ubuntu font nor DejaVu Sans was found")


def button(words):
    """The yellow button, as a see-through picture SCALE times the size it is pasted at."""
    s = SCALE
    letters = font(34 * s)
    left, top, right, bottom = letters.getbbox(words)
    triangle, gap, pad_x, height = 30 * s, 16 * s, 34 * s, 84 * s
    width = pad_x + triangle + gap + (right - left) + pad_x
    picture = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    draw = ImageDraw.Draw(picture)
    draw.rounded_rectangle((0, 0, width - 1, height - 1), radius=height // 2, fill=YELLOW)
    middle = height // 2
    draw.polygon([(pad_x, middle - triangle * 0.56), (pad_x, middle + triangle * 0.56), (pad_x + triangle * 0.92, middle)],
                 fill=DARK)
    # The words sit by their capital letters' height, so that they look centred beside the triangle.
    cap_top, cap_bottom = letters.getbbox("W")[1], letters.getbbox("W")[3]
    draw.text((pad_x + triangle + gap - left, middle - (cap_top + cap_bottom) // 2), words, font=letters, fill=DARK)
    return picture.resize((width // s, height // s), Image.LANCZOS)


def poster(video, at):
    frame = Image.open(io.BytesIO(run("ffmpeg", "-v", "error", "-ss", str(at), "-i", str(video), "-frames:v", "1",
                                      "-f", "image2pipe", "-vcodec", "png", "-"))).convert("RGB")
    if frame.width * SIZE[1] != frame.height * SIZE[0]:
        sys.exit(f"poster.py: {video} is {frame.width}×{frame.height}, not upright 9 to 16")
    frame = frame.resize(SIZE, Image.LANCZOS)
    seconds = float(run("ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(video)))
    over = button(f"Watch on YouTube · {round(seconds)} s")
    frame.paste(over, ((SIZE[0] - over.width) // 2, round(SIZE[1] * BUTTON_CENTRE) - over.height // 2), over)
    return frame, seconds


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out-dir", type=Path, default=REPO / "docs/images",
                        help="the folder to write the two pictures in (default: docs/images)")
    args = parser.parse_args()
    args.out_dir.mkdir(parents=True, exist_ok=True)
    for video, name, at in VIDEOS:
        video = REPO / video
        if not video.exists():
            sys.exit(f"poster.py: {video} is missing: make it with reel.py or chief_reel.py first")
        picture, seconds = poster(video, at)
        out = args.out_dir / name
        picture.save(out, quality=88, optimize=True, progressive=True)
        print(f"{out}: {picture.width}×{picture.height}, {out.stat().st_size / 1000:.0f} kB, "
              f"the frame at {at} s of {video.name} ({seconds:.1f} s long)")


if __name__ == "__main__":
    main()
