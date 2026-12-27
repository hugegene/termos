# Plan: the two videos take the place of the two demo GIFs, on the README and on the site

**Status:** done: pushed as commit `548b8e8` on 2026-12-28, and looked at as GitHub and GitHub Pages serve it
(see **Built**, at the end) · **Date:** 2026-12-28 ·
**Asked by:** the user ("replace the 2 gifs on the github and github page with the video(s)", and on
2026-12-28 "the links of the youtube videos"), in the issue
`~/tos-issues/doing/2026-12-27-2211-termos-replace-demo-gifs-with-videos.md` ·
**Builds on:** [the two marketing videos](2026-12-21-reel-and-short.md), [the `tos chief` video](2026-12-27-chief-reel.md),
[the site](2026-11-13-github-pages.md) ·
**Findings:** [the YouTube videos in a page and in a README](../findings/2026-12-28-youtube-videos-on-readme-and-site.md),
[the two pages as served after the push](../findings/2026-12-28-videos-as-served.md),
[how a video shows on the README and on the site](../findings/2026-12-27-video-on-readme-and-site.md)

## Decision

There are four places: the top of the README, the `tos chief` section of the README, the top of the site and
the `tos chief` section of the site. Each showed a GIF, and each now shows a video.

| Place | Showed | Shows now |
|---|---|---|
| `README.md`, at the top | `docs/images/demo-short.gif` | a still picture of the companion video, 360 pixels wide and centred, with a line under it. Both are links to `https://www.youtube.com/shorts/ywo8SPe5G3o` |
| `README.md`, under "tos chief" | `docs/images/chief-demo.gif`, a link to `docs/chief.md` | a still picture of the `tos chief` video, the same way. Both are links to `https://www.youtube.com/shorts/DG4FdkNvbkk` |
| `site/index.html`, under the install line | `demo-short.gif` | a YouTube player, upright, 360×640 pixels, that plays the companion video in the page |
| `site/index.html`, under "tos chief" | `chief-demo.gif`, loaded from `raw.githubusercontent.com` | a YouTube player, the same shape, that plays the `tos chief` video in the page |

- **The site plays, the README links.** The site is our own HTML, so a player can stand in it. GitHub removes
  `<iframe>` from a README, so there a picture is the link: one click opens the video on YouTube.
- **The site's players come from `www.youtube-nocookie.com`.** Measured: both that address and
  `www.youtube.com/embed/…` play the videos in a page. The first set no cookies, before or after playing; the
  second set five when the page loaded.
- **The README's pictures are made from the video files, by a new script, `scripts/demo/poster.py`.** Each is
  a frame of the video's opening scene, which says what the video is ("Meet termos: the terminal workspace for
  Claude Code"), with a yellow "Watch on YouTube" button drawn under the terminal, so that it reads as a video
  and not as a screenshot. They are `docs/images/termos-reel-poster.jpg` and
  `docs/images/termos-chief-reel-poster.jpg`.
- **Both GIF files stay in git,** because each still has a use:
  - `docs/images/demo-short.gif`: `scripts/social-preview/render.py` makes the link-preview picture from a
    frame of it, and `scripts/demo/record.py` makes it together with the full tour. Nothing shows it any more,
    so `.github/workflows/pages.yml` stops copying it into the site.
  - `docs/images/chief-demo.gif`: `docs/chief.md`, the guide, still shows it. The guide gets a link to the
    video under it.
- **`docs/images/finder-demo.gif`, the full tour, is not touched.** The user asked about two GIFs, and this
  third one is on the README only, folded under "Watch the full tour".

```
 a reader's browser                                   GitHub                               YouTube
┌──────────────────────────────┐  1. the README page  ┌───────────────────────────┐        ┌──────────────────────────┐
│ github.com/hugegene/termos   │ ◀─────────────────── │ README.md, and            │        │ the two videos:          │
│  a picture with a button     │                      │ docs/images/*-poster.jpg  │        │  /shorts/ywo8SPe5G3o     │
│                              │  2. a click on the picture: the browser opens the link    │  /shorts/DG4FdkNvbkk     │
│                              │ ────────────────────────────────────────────────────────▶ │                          │
├──────────────────────────────┤  3. index.html       ┌───────────────────────────┐        │                          │
│ termos.ji-eeo.com            │ ◀─────────────────── │ GitHub Pages: site/       │        │                          │
│  ┌────────────────────────┐  │                      └───────────────────────────┘        │                          │
│  │ <iframe>, 360×640      │  │  4. the player, from www.youtube-nocookie.com/embed/<id>  │                          │
│  │ the YouTube player     │ ◀──────────────────────────────────────────────────────────── │                          │
│  │                        │  │  5. a click on play: the video's pictures and sound       │                          │
│  └────────────────────────┘ ◀──────────────────────────────────────────────────────────── │                          │
└──────────────────────────────┘                                                           └──────────────────────────┘
```

### Example: a reader at the top of the README

1. They open `https://github.com/hugegene/termos`. Under the first paragraph, where the GIF played by itself,
   there is an upright picture: the termos logo, "Meet termos: the terminal workspace for Claude Code", the
   terminal with Claude Code and its plan beside it, and a yellow button, "Watch on YouTube · 54 s".
2. They click the picture, or the line under it, "Watch the video". The browser opens
   `https://www.youtube.com/shorts/ywo8SPe5G3o`, and the video plays there with its voice-over.

### Example: a visitor on the site

1. They open `https://termos.ji-eeo.com/`. Under the install line and its three buttons there is an upright
   YouTube player showing a picture of the video and YouTube's play button.
2. They click it. The video plays inside the page, with sound and YouTube's controls. The page stays where it is.
3. They scroll to "tos chief". The second player loads when it comes near the window (`loading="lazy"`), and
   plays the `tos chief` video the same way.

## Options considered

### The site

| Option | For | Against |
|---|---|---|
| **A YouTube player from `www.youtube-nocookie.com/embed/<id>`** (chosen) | Plays in the page. No cookies, measured. Nothing more in git | The picture it shows before a click is the one YouTube chose, a frame from the middle of the video |
| A YouTube player from `www.youtube.com/embed/<id>`, the address in the issue | Plays in the page | Five cookies on the visitor's browser as soon as the page loads, measured. The site says nothing about cookies today |
| Our own picture, replaced by the player when clicked | Our own opening picture; nothing is loaded from YouTube until a click | Needs a script in the page, and the pictures copied into the site. On phones the video may need a second tap to start (an **estimate**, from how such pages are known to behave, not measured) |
| The video files themselves, in a `<video>` element | Could start by itself, silent, as the GIF did | 16.6 MB more in git. The user asked for the YouTube links |

### The README

| Option | For | Against |
|---|---|---|
| **A still picture of the video, made by us, as a link** (chosen) | Shows what the video is before the click. The picture is in git, so it doesn't change unless we change it | Two more files in git (their sizes are in the finding) |
| YouTube's own picture of the video (`i.ytimg.com/vi/<id>/oardefault.jpg`), as a link | No file in git | YouTube chose a frame from the middle of each video, which doesn't say what the video is. It has no play button, so it reads as a screenshot |
| The link alone, as words | Smallest | Nothing to see where the animation was |
| The video file uploaded to GitHub, which shows a player in the README | Plays in the README | Not what the user asked for: they asked for the YouTube links. This machine's `gh` can't upload it ([finding](../findings/2026-12-27-video-on-readme-and-site.md)) |

### Which YouTube address the README links to

`https://www.youtube.com/shorts/<id>`, the links the user posted and the issue names. The same videos also open
as `https://www.youtube.com/watch?v=<id>`.

### The two GIF files

| Option | For | Against |
|---|---|---|
| **Keep both** (chosen) | The link-preview picture is still made from `demo-short.gif`; `docs/chief.md` still shows `chief-demo.gif`, which shows the pull request first and has no sound, as a guide's picture should | Two files, 1.7 MB together, that the README and the site no longer show |
| Delete both | Fewer files | `scripts/social-preview/render.py` would need another source for its frame, `scripts/demo/record.py` and `scripts/demo/chief.py` would lose what they make, and `docs/chief.md` would lose its picture. None of that was asked for |

## Steps

1. `scripts/demo/poster.py`: takes one frame of each video in `dist/`, draws the button, writes the two
   pictures to `docs/images/`.
2. `README.md`: the two pictures as links, where the two GIFs were. The "Development" section says what makes
   them.
3. `site/index.html`: the two players, where the two GIFs were, with a link to YouTube in each caption for
   visitors whose browser blocks the player.
4. `.github/workflows/pages.yml`: no longer copies `demo-short.gif` into the site, and no longer deploys when
   it changes.
5. `docs/chief.md`: a link to the video under its GIF.
6. `CLAUDE.md`: what `poster.py` is, and what to change when a video is posted again (a new upload has a new
   address).
7. Look at the site served from this machine, at desktop and phone widths, and play both videos in it. Look
   at the README's two blocks at GitHub's width.
8. **After the user says to push:** look at `https://github.com/hugegene/termos` and
   `https://termos.ji-eeo.com/` as they are served.

## Built (2026-12-28)

All eight steps are done. Steps 1 to 7 were done before the push, and step 8 after it.

| File | What changed |
|---|---|
| `scripts/demo/poster.py` | New. Makes the two pictures |
| `docs/images/termos-reel-poster.jpg`, `docs/images/termos-chief-reel-poster.jpg` | New. 720×1280 pixels, 136 kB and 118 kB |
| `README.md` | The two pictures, as links, where the two GIFs were. "Development" names `poster.py` and no longer calls `demo-short.gif` a GIF "above" |
| `site/index.html` | The two players where the two GIFs were, a link to YouTube in each caption, and a style for an upright player in place of the style for a picture |
| `.github/workflows/pages.yml` | No longer copies `docs/images/demo-short.gif` into the site, nor deploys when it changes |
| `docs/chief.md` | A link to the `tos chief` video under its GIF, which stays |
| `CLAUDE.md` | `poster.py`, and what to do after a video is made or posted again |
| `docs/findings/scripts/2026-12-28-chrome_page.py` | New. The script the finding's screenshots and clicks were made with |

**Checked,** all from this machine ([finding](../findings/2026-12-28-youtube-videos-on-readme-and-site.md)):

| Check | Result |
|---|---|
| The site, put together as `pages.yml` does and served from this machine, 1280 pixels wide | Both players are 360×640 pixels and centred. A click on each plays its video in the page |
| The same at 390 and 320 pixels wide | The players are 358×636 and 288×512 pixels; the page is not wider than the window |
| Cookies after both videos played | None |
| The README's two blocks in a page as wide as GitHub's | Each picture is 360×640 pixels, centred, and it and the line under it link to the video's address on YouTube |
| `python3 scripts/demo/poster.py`, run twice | The same two files, byte for byte |

**Checked after the push** (commit `548b8e8`, at the user's word), as the two pages are served
([finding](../findings/2026-12-28-videos-as-served.md)):

| Check | Result |
|---|---|
| `https://termos.ji-eeo.com/` | The served page is `site/index.html`, byte for byte, deployed 20 seconds after the push. A click on each player played its video in the page. No cookies |
| `https://github.com/hugegene/termos` | Both pictures show, 360×640 pixels and centred, where the GIFs were. One click on each opened its video on YouTube, playing |
| `https://termos.ji-eeo.com/demo-short.gif` | 404, as intended: the site no longer carries the file |
| `docs/chief.md` on GitHub | Links to the `tos chief` video |

**Asked after the push:** "README.md cannot play the video embedded?" No, not from YouTube: GitHub's renderer
turns a YouTube player into text and removes a `<video>` tag (measured in the same finding). The one way is
the fourth row of "The README" under "Options considered": the video files uploaded to GitHub as attachments.
Not done; it is the user's to decide.
