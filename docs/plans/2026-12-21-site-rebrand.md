# Plan: rebrand the Pages site with the colours of color_scheme.png, and a new logo

**Status:** done, live at https://termos.ji-eeo.com/, except step 5 of **Changed 2026-12-21, later**: the user
uploads the new link-preview image to GitHub · **Date:** 2026-12-21 · **Asked by:** the user
("can we rebrand the website with colors from color_scheme.png. could we have another logo?") · **Changes:**
[the GitHub Pages plan](2026-11-13-github-pages.md), whose page used Catppuccin Latte with a Mocha install box

## Decision

**The site at `https://termos.ji-eeo.com/` takes the three colours of `color_scheme.png`: purple `#4c157d`,
cyan `#25b9db` and yellow `#fcc316`, on white. It gets a new logo, `site/logo.svg`, used in the hero and as the
favicon.**

**The logo:** a purple rounded tile with a white `>` prompt and a yellow `_` cursor. Below them, a cyan wave and a
yellow wave flow across the bottom, with white gaps between them, as the bands in `color_scheme.png` have. It's
drawn as shapes, not text, so it looks the same without any font.

```
┌──────────────────────┐
│  ▶                   │   purple tile, white ">"
│     ▶     ━━━        │   yellow "_" cursor
│  ▶                   │
│ ~~~~~~~~~~~~~~~~~~~~ │   white gap
│ ≈≈≈≈≈≈ cyan ≈≈≈≈≈≈≈≈ │
│ ~~~~~~~~~~~~~~~~~~~~ │   white gap
│ ≈≈≈≈≈ yellow ≈≈≈≈≈≈≈ │
└──────────────────────┘
```

**Where each colour goes.** [The contrast finding](../findings/2026-12-21-brand-colour-contrast.md) shows that
only purple can be text on white. Cyan (2.3:1) and yellow (1.6:1) are too light, so they're used as fills and
stripes:

| Part of the page | Before (Catppuccin) | After |
|---|---|---|
| Page background | `#eff1f5` grey-blue | white, with `#f6f2fb` (a light purple tint) for table headers and code |
| Body text, subtext, muted | `#4c4f69`, `#5c5f77`, `#6c6f85` | purple-black inks `#2a1a3d`, `#5b4b6e`, `#6f6282` (16:1, 7.9:1, 5.6:1) |
| "termos", "a terminal OS", card titles, links | mauve `#8839ef`, blue `#1e66f5` | brand purple `#4c157d` (12.3:1); "a terminal OS" also gets a yellow highlighter stripe behind its lower half (purple on yellow is 7.6:1) |
| Main button "View on GitHub" | blue | purple, white text |
| Top of the page | nothing | a 6 px stripe: purple, cyan, yellow |
| The three feature cards | plain | a 4 px top border, one per colour: purple, cyan, yellow |
| "termos" in the hero | green `>_` before the name | the logo before the name |
| Install box (a terminal) | Mocha `#1e1e2e` | purple-black `#1c0f2e`; the `$` in cyan (7.8:1), the command light, **Copied** in yellow |
| Demo GIF frames | grey border, grey shadow | the same purple-black, with a purple-tinted shadow |
| Favicon | the green `>_` on dark, inline | `logo.svg` |
| `theme-color` (the phone's browser bar) | `#eff1f5` | `#4c157d` |

## Options considered

**The logo.** I drafted three concepts and compared them at 160, 64, 32 and 16 pixels, on white and on a dark
browser tab:
- **A: the swatch's three bands cut diagonally across a tile, a `>` on the purple band.** It looked clipped, the
  yellow band all but disappeared, and there was no room for the cursor.
- **B: three chevrons, purple, cyan and yellow, and a purple `_`.** It has energy, but it reads like a
  fast-forward button, and the purple chevron vanishes on a dark tab.
- **C: a purple tile with a white `>_`, the cyan and yellow waves along the bottom (chosen).** It reads as a
  terminal at 16 pixels and on both backgrounds, and it carries all three colours. A yellow cursor (chosen) beat a
  white one, because it ties the prompt to the waves.

**The page.**
- **The swatch's waves as a big hero background:** striking, but they fight the install line, which is the point
  of the page, and they're hard to keep tidy at phone widths. The waves stay in the logo, with a thin stripe at
  the top of the page.
- **Cyan links, darkened to `#0a7894`:** they pass (5.1:1), but a dark teal next to the purple reads as a fourth
  colour. Links stay purple.

## Steps

1. `site/logo.svg`: concept C, the yellow cursor.
2. `site/index.html`:
   - the new colour variables
   - the top stripe and the card borders
   - the logo in the hero, with `alt=""`, since the `<h1>` still says "termos"
   - `<link rel="icon" href="logo.svg" type="image/svg+xml">`
   - `theme-color`
3. Check the page in headless Chrome at 1280 and 390 pixels wide.
4. Commit on `main`. Pushing (the user's call) redeploys it through the `Pages` workflow. `pages.yml` copies all
   of `site/`, so `logo.svg` needs no change there.

**Not in this plan at first** (both added later the same day; see **Changed 2026-12-21, later**):
- **The social preview, `docs/images/social-preview.png`:** a dark Catppuccin card, used as `og:image` and as the
  repo's GitHub preview. Remaking it in the new colours is a follow-up. GitHub's copy is uploaded by hand
  (Settings → General → Social preview).
- **The README:** it has no logo yet. The logo could go at its top.
- **The `color_scheme.png` file** in the repo's root is the user's and stays untracked. Its three colours are
  recorded in the finding.

## Built (2026-12-21)

- Steps 1 and 2 done: `site/logo.svg`, and the restyled `site/index.html`.
- **Checked in headless Chrome** (Google Chrome, `--headless=new`), with `site/` and the two images copied together
  as `pages.yml` does, at 1280 and 390 pixels wide:
  - **Desktop:** the stripe, the logo beside "termos", the highlighted "a terminal OS", the install line on one
    line with **Copy**, the purple button, the three cards with their purple, cyan and yellow tops, and the table
    on the light tint.
  - **Phone:** the command wraps inside the box, with **Copy** below it; the buttons wrap onto two rows; the cards
    stack.
  - After the first look, "a terminal OS" got 12 px below it, not 6, so the highlighter doesn't crowd the
    tagline.
- **Not checked:** the favicon in a real browser tab. Headless Chrome doesn't show tabs, but the logo renders at
  16 pixels in the comparison sheet.
- **Deployed:** pushing `7a4f1a0` ran the `Pages` workflow (run 50762102893), which succeeded. The live page has
  `theme-color` `#4c157d`, `--purple: #4c157d`, the logo in the hero and `rel="icon" href="logo.svg"`, and
  `https://termos.ji-eeo.com/logo.svg` answers `200 image/svg+xml 974B`.

## Changed 2026-12-21, later: the link-preview image and the README

**Asked by:** the user ("update the link-preview image and README too").

**Decision:**
- **A new `docs/images/social-preview.png`** (1280×640) in the new colours, made by a script so it can be made
  again: `scripts/social-preview/render.py`. The script:
  - takes a frame of `docs/images/demo-short.gif`
  - crops off the caption bar along the frame's bottom
  - lays the frame out beside the logo and the name in `scripts/social-preview/card.html`
  - screenshots the result with headless Chrome
- **The README** gets the logo above its heading, linked to the site, and its platforms badge turns from shields'
  blue to the brand purple. The Rust badge stays orange, Rust's own colour.

```
 docs/images/demo-short.gif ──1 frame 112, caption cropped──▶ ┌──────────────────────────────┐
 site/logo.svg ───────────────2 copied─────────────────────▶ │ scripts/social-preview/       │
 scripts/social-preview/card.html ─3 copied────────────────▶ │ render.py, in a temp folder   │
                                                             └──────────────┬───────────────┘
                                                4 google-chrome --headless --screenshot, 1280×640
                                                                            ▼
                                          docs/images/social-preview.png ──5 pages.yml copies it──▶ og:image
                                                                         ──6 the user uploads it──▶ GitHub's preview
```

**The card's layout:** the same look as the site:
- the three-colour stripe along the top
- on the left: the logo and "termos" in purple, "a terminal OS" with the yellow highlighter, "Drop all desktop
  apps, use tos.", and the address `termos.ji-eeo.com`
- on the right: the frame in the purple-black terminal box
- the cyan and yellow waves of the logo running along the bottom of the card

**Which frame:** frame 112 (31.7 s), the finder previewing `snapshot.png`. In a thumbnail it's the most eye-catching
frame, and its blue sky matches the brand cyan. The text-heavy frames of Claude writing `plan.md` turn into grey
noise at link-preview size. The old preview used the same picture, from the full tour.

**Changed 2026-12-27:** the short GIF was recorded again and has 100 frames. The same scene is now frame 98
(33.7 s), which is `render.py`'s default.

**Changed 2026-12-27, later:** recorded once more, with bigger captions: 108 frames, 832×630. The same scene
is now frame 105 (32.1 s), `render.py`'s new default. The script finds the caption bar by its colour, so the
taller bar needed no change: the frame is 832×579 after the crop.

**Steps:**
1. `scripts/social-preview/card.html` and `render.py`. Render the card, look at it, adjust.
2. `README.md`: the logo, linked to `https://termos.ji-eeo.com/`, and the purple platforms badge.
3. `CLAUDE.md`: list `scripts/social-preview/` in the layout.
4. Commit on `main`. Pushing (the user's call) redeploys the site, whose `og:image` is the new image.
5. *(user)* Upload the new image in GitHub's Settings → General → Social preview. Refresh old previews where the
   link was shared (Telegram's @WebpageBot, LinkedIn's Post Inspector, Facebook's Sharing Debugger).

**Built (later, 2026-12-21):**
- Steps 1 to 3 done.
- `python3 scripts/social-preview/render.py` made `docs/images/social-preview.png`: 1280×640, 208,640 bytes, which
  is under GitHub's 1 MB limit for social previews. Frame 112 is 832×579 after the caption crop, from 832×618.
- I looked at the card at full size:
  - The text column ends well above the waves.
  - The terminal box overlaps the cyan wave a little, on purpose.
  - The frame itself keeps the app's own Catppuccin colours, since it's a real screenshot.
- The README's top, with the logo at 96 px above the heading and the purple platforms badge, was checked in a local
  approximation of GitHub's styles in headless Chrome. It hasn't been seen on github.com itself yet.
- **Deployed:** pushing `491cf76` ran the `Pages` workflow (run 50765935192), which succeeded. The live
  `https://termos.ji-eeo.com/social-preview.png` is byte-for-byte the new image (md5 `ab23f6cb…`).
- **Not done (user):** step 5, uploading the image in GitHub's Settings → General → Social preview.
