# Finding: how big the demos' captions can be on one line

**Date:** 2026-12-27 · **Plans:** [a demo animation for the README](../plans/2026-11-13-finder-demo-gif.md)
(its section "The copy is made in the docs pane, and the captions are bigger") and
[the demo of `tos chief`](../plans/2026-12-27-chief-demo-gif.md).

## Question

The user asked for bigger captions under the animations. The captions are one line of 15-pixel text in a bar
40 pixels high, under a terminal 832 pixels wide. How big can the text be before captions stop fitting on one
line? The choice of size, and whether a caption may take two lines, depends on it.

## Method

Pillow's `ImageDraw.textlength`, with the fonts `render_captions` in `scripts/demo/record.py` uses (DejaVu Sans
for the words, DejaVu Sans Mono Bold for the keys, which are drawn in a box), on the 28 captions planned for the
finder demo and the 8 longest of `scripts/demo/chief.py`. A caption has 14 pixels of margin on each side, so 804
pixels are free. "sped up 12×" stands for the speed that is filled in when recording.

## Results

| Text size (words / keys) | Finder demo: widest caption | Finder captions over 804 px | `tos chief` demo: widest caption | Its captions over 804 px | Over two lines (1608 px) |
|---|---|---|---|---|---|
| 15 / 14 px (now) | 495 px | 0 | 687 px | 0 | 0 |
| 20 / 18 px | 661 px | 0 | 917 px | 5 | 0 |
| 22 / 20 px | 727 px | 0 | 1008 px | 5 | 0 |
| 24 / 22 px | 793 px | 0 | 1100 px | 7 | 0 |

At 22 pixels, the two widest captions of the finder demo:

```
727  Claude writes the plan, and the docs pane opens it (sped up 12×)
716  Images show for real in kitty, iTerm2, WezTerm, Ghostty or xterm
```

and those of the `tos chief` demo:

```
1008  The poller asks GitHub which pull requests need you (every minute; here, every 3 seconds)
 981  New line: your review is requested on pull request 2, and the poller opened the tab rev-2
 678  Claude, in your clone, reviews the pull request (sped up 12×)
 764  `* rev-2`: the review is ready, and nothing is posted until you say so
 888  Claude writes the task down as an issue: a Markdown file in todo/ (sped up 12×)
 902  New line: the poller found the issue, and opened a tab for it in the folder it names
 778  Solved. One issue at a time: the next one waits until you close this tab
 992  New line: the tab is gone, so the issue moved to done/ and the next one in todo/ can start
```

## Conclusions

- **22 pixels for the words and 20 for the keys** is about one and a half times the old size, and every caption
  of the finder demo still fits on one line with 77 pixels to spare. At 24 pixels the widest would have 11.
- **The `tos chief` demo's captions need two lines** at any size above the old one, unless they are cut to about
  two thirds of their words. They explain what the poller just did, so they wrap instead.
- **The bar's height follows the captions:** one line where every caption of an animation fits (the finder
  demos), two lines where one does not (the `tos chief` demo).
