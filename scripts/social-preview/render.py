#!/usr/bin/env python3
"""Make docs/images/social-preview.png, the 1280×640 link-preview image.

It's the site's og:image (pages.yml copies it in) and, uploaded by hand in GitHub's Settings → General → Social
preview, the repo's own. The steps:

  1. Take one frame of docs/images/demo-short.gif and crop off the caption bar along its bottom.
  2. Copy that frame, site/logo.svg and card.html (next to this script) into a temporary folder.
  3. Screenshot card.html with headless Chrome at 1280×640.

Run it from anywhere, after re-recording the demo or changing the logo or the card:

  python3 scripts/social-preview/render.py               # frame 112: the finder previewing a picture
  python3 scripts/social-preview/render.py --frame 52    # another frame of the short GIF

It needs Pillow and Google Chrome or Chromium. Plan: docs/plans/2026-12-21-site-rebrand.md.
"""

import argparse
import pathlib
import shutil
import subprocess
import sys
import tempfile

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).resolve().parent
SIZE = (1280, 640)


def crop_caption(frame):
    """The short GIF puts a caption bar under the terminal: rows the colour of the bottom corner, edge to edge.

    Only the side columns are compared, because the caption's text sits in between them. If nothing looks like a
    caption (more than a fifth of the frame would go), the frame is kept whole.
    """
    width, height = frame.size
    pixels = frame.load()
    bar = pixels[2, height - 1]
    top = height - 1
    while top > 0 and pixels[2, top - 1] == bar and pixels[width - 3, top - 1] == bar:
        top -= 1
    if height - top > height // 5:
        return frame
    return frame.crop((0, 0, width, top))


def find_chrome():
    for name in ("google-chrome", "google-chrome-stable", "chromium", "chromium-browser"):
        path = shutil.which(name)
        if path:
            return path
    sys.exit("render.py: no google-chrome or chromium on PATH")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--gif", type=pathlib.Path, default=ROOT / "docs/images/demo-short.gif")
    parser.add_argument("--frame", type=int, default=112, help="the frame of the GIF to show (default: 112)")
    parser.add_argument("--out", type=pathlib.Path, default=ROOT / "docs/images/social-preview.png")
    args = parser.parse_args()

    gif = Image.open(args.gif)
    if not 0 <= args.frame < gif.n_frames:
        sys.exit(f"render.py: {args.gif} has frames 0 to {gif.n_frames - 1}")
    gif.seek(args.frame)
    frame = crop_caption(gif.convert("RGB"))

    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        frame.save(tmp / "frame.png")
        shutil.copy(ROOT / "site/logo.svg", tmp / "logo.svg")
        shutil.copy(HERE / "card.html", tmp / "card.html")
        shot = tmp / "card.png"
        subprocess.run(
            [find_chrome(), "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
             "--virtual-time-budget=3000", f"--window-size={SIZE[0]},{SIZE[1]}", f"--screenshot={shot}",
             (tmp / "card.html").as_uri()],
            check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=120)
        card = Image.open(shot)
        if card.size != SIZE:
            sys.exit(f"render.py: Chrome made a {card.size[0]}×{card.size[1]} image, not {SIZE[0]}×{SIZE[1]}")
        card.convert("RGB").save(args.out, optimize=True)
    print(f"{args.out}: {SIZE[0]}×{SIZE[1]}, frame {args.frame} of {args.gif.name} "
          f"({frame.size[0]}×{frame.size[1]} after the caption crop), {args.out.stat().st_size} bytes")


if __name__ == "__main__":
    main()
