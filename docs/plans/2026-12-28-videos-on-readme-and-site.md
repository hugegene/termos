# Plan: the two videos take the place of the two demo GIFs, on the README and on the site

**Status:** done: pushed as commit `548b8e8` on 2026-12-28, and looked at as GitHub and GitHub Pages serve it
(see **Built**, at the end) · **Changed:** 2026-12-29,
[both pages link to Jieeo's YouTube channel and Facebook Page](#changed-2026-12-29-links-to-jieeos-youtube-channel-and-facebook-page):
pushed as commit `e3669b5` on 2026-12-29, and looked at as served; then
[the site got a YouTube and a Facebook button](#changed-2026-12-29-youtube-and-facebook-buttons-beside-view-on-github),
pushed as commit `a2c52ac` on 2026-12-29; then
[the site got links to Jieeo's X account](#changed-2027-01-01-links-to-jieeos-x-account-on-the-site), pushed as
commit `d530ddf` on 2027-01-01 · **Date:** 2026-12-28 ·
**Asked by:** the user ("replace the 2 gifs on the github and github page with the video(s)", and on
2026-12-28 "the links of the youtube videos"), in the issue
`~/tos-issues/doing/2026-12-27-2211-termos-replace-demo-gifs-with-videos.md` ·
**Builds on:** [the two marketing videos](2026-12-21-reel-and-short.md), [the `tos chief` video](2026-12-27-chief-reel.md),
[the site](2026-11-13-github-pages.md) ·
**Findings:** [the YouTube videos in a page and in a README](../findings/2026-12-28-youtube-videos-on-readme-and-site.md),
[the two pages as served after the push](../findings/2026-12-28-videos-as-served.md),
[how a video shows on the README and on the site](../findings/2026-12-27-video-on-readme-and-site.md)

## Decision

*Changed 2026-12-29:* both pages got links to Jieeo's YouTube channel and Facebook Page. The four places
below show what they showed. See
[the change](#changed-2026-12-29-links-to-jieeos-youtube-channel-and-facebook-page), at the end.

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

## Changed 2026-12-29: links to Jieeo's YouTube channel and Facebook Page

**Asked by** the user, right after the third marketing video
([`tos chief` explained as a kitchen, in drawings](2026-12-28-diagram-reel.md)) was posted: "could you add the
Jieeo facebook and youtube page to the README and github page too?" · **Findings:**
[Jieeo's two addresses, and the links on the README and the site](../findings/2026-12-29-jieeo-links-on-readme-and-site.md),
[the links as served after the push](../findings/2026-12-29-jieeo-links-as-served.md)

### Decision

| Place | Had | Has now |
|---|---|---|
| `README.md`, the row of badges at the top | four badges | two more: "YouTube: Jieeo", a link to `https://www.youtube.com/@Jieeo000`, and "Facebook: Jieeo", a link to `https://www.facebook.com/jiee000` |
| `site/index.html`, under the first video | the video's caption | under it, "More videos: Jieeo on YouTube · Jieeo on Facebook", the same two links |
| `site/index.html`, the footer | four links | the same two links after them |

- **The two addresses** are the ones Facebook and YouTube gave for the Page and the channel that the three
  videos are posted on (in the finding).
- **The videos stay as they were:** the four places of the first decision show what they showed.
  - The user first asked for more: "could you replace this tos-chief video on the README and github page",
    meaning the video in drawings in place of the recording of `tos chief`.
  - That was built on this machine, and then taken back at the user's word, before anything was pushed: "wait
    sorry dont swap the video on README and github page. just add the facebook and youtube page links".
  - What building it showed is in the finding, for the day it is wanted: the video in drawings plays in the
    site's player, and which frame makes a good picture for the README.

```
 a reader's browser                                   GitHub                               YouTube and Facebook
┌──────────────────────────────┐  1. the README page  ┌───────────────────────────┐        ┌───────────────────────────┐
│ github.com/hugegene/termos   │ ◀─────────────────── │ README.md                 │        │ Jieeo's channel:          │
│  badge "YouTube: Jieeo"      │  2. the two badges' pictures, from img.shields.io         │  youtube.com/@Jieeo000    │
│  badge "Facebook: Jieeo"     │     (through GitHub's own image proxy)                    │                           │
│                              │  3. a click on a badge: the browser opens the link        │ Jieeo's Page:             │
│                              │ ────────────────────────────────────────────────────────▶ │  facebook.com/jiee000     │
├──────────────────────────────┤  4. index.html       ┌───────────────────────────┐        │                           │
│ termos.ji-eeo.com            │ ◀─────────────────── │ GitHub Pages: site/       │        │                           │
│  "More videos: Jieeo on      │                      └───────────────────────────┘        │                           │
│   YouTube · Jieeo on         │  5. a click on either link, under the first video         │                           │
│   Facebook", and the footer  │     or in the footer: the browser opens it                │                           │
│                              │ ────────────────────────────────────────────────────────▶ │                           │
└──────────────────────────────┘                                                           └───────────────────────────┘
```

### Example: a visitor on the site

1. They open `https://termos.ji-eeo.com/` and play the first video in the page.
2. Under the video's caption they read "More videos: Jieeo on YouTube · Jieeo on Facebook", and click the
   first. The browser opens `https://www.youtube.com/@Jieeo000`, the channel, where the three videos are.
3. A visitor who scrolls to the end instead finds the same two links in the footer, after "tos chief".

### Options considered

| Question | Option | For | Against |
|---|---|---|---|
| Where the links go in the README | **Two badges in the row at the top** (chosen) | Seen without scrolling, and where a README's links of this kind are looked for. The same badge service as the four there | A badge says little about what Jieeo is |
| | A line of words under the first video | Says "more videos" | Easy to miss between the video and the install lines |
| Where they go on the site | **A line under the first video, and the footer** (chosen) | "More videos" stands where a video has just been watched; the footer is where such links are looked for | Two places for two links |
| | Buttons beside "View on GitHub" | Most visible | Five buttons in the row, and installing is the page's point |

### Steps

1. `README.md`: the two badges.
2. `site/index.html`: the line under the first video, and the footer.
3. `CLAUDE.md`: that both pages link to the channel and the Page.
4. Look at the site served from this machine, and at the README's badges at GitHub's width.
5. **After the user says to push:** look at both pages as they are served.

All five steps are done (2026-12-29). Steps 1 to 4 were done before the push, and their results are in the
first finding. The user then said "yes" to committing and pushing, and step 5 followed the push of commit
`e3669b5` ([finding](../findings/2026-12-29-jieeo-links-as-served.md)):

| Check | Result |
|---|---|
| `https://termos.ji-eeo.com/` | The served page is `site/index.html`, byte for byte, deployed within 30 seconds of the push. The two links are under the first video and in the footer |
| `https://github.com/hugegene/termos` | The six badges are on one line under the title, and the two new ones link to the channel and the Page |
| The two addresses, in a browser that is signed in nowhere | The channel opens. The Page opens under a box that asks to log in and can be closed; its first post is the Reel of 2026-12-29 |

## Changed 2026-12-29: YouTube and Facebook buttons beside "View on GitHub"

**Asked by** the user, after the links above were pushed: "can we add the facebook and youtube button alongside
"view on github" button for temos github page", in the issue
`~/tos-issues/doing/2026-12-29-0120-termos-site-youtube-and-facebook-buttons.md`. This replaces the choice in
the table above, which had turned down buttons in that row.

### Decision

The row under the install line of `site/index.html` gets two buttons, right after "View on GitHub":

```
┌────────────────┐ ┌───────────┐ ┌────────────┐ ┌────────────────┐ ┌───────────────┐
│ View on GitHub │ │ ▶ YouTube │ │ ⓕ Facebook │ │ Latest release │ │ Read the docs │
└────────────────┘ └─────┬─────┘ └─────┬──────┘ └────────────────┘ └───────────────┘
                         │ 1. a click  │ 1. a click
                         ▼             ▼
      youtube.com/@Jieeo000           facebook.com/jiee000
```

- **Look:** the white style of the other secondary buttons, with each service's logo in its own colour, drawn
  as SVG inside the page, so nothing more is loaded. "View on GitHub" stays the only purple button.
- **The text links stay,** under the first video and in the footer: the user didn't ask to remove them.

**Example:** a visitor on a phone opens `https://termos.ji-eeo.com/`, sees "YouTube" beside "View on GitHub",
and taps it. The browser opens `https://www.youtube.com/@Jieeo000`. The row wraps onto more lines there.

### Steps

1. `site/index.html`: the two buttons and the style of their logos.
2. `CLAUDE.md`: where the site links to the channel and the Page.
3. Look at the row on a wide window and at 390 and 320 pixels wide.
4. **After the user says to push:** look at the page as it is served.

All four steps are done (2026-12-29). After the push of commit `a2c52ac`, `https://termos.ji-eeo.com/` serves
`site/index.html`, byte for byte. Before it, seen in Chrome from the files on this machine:

| Window | The row |
|---|---|
| 1280 pixels wide | all five buttons on one line |
| 390 pixels wide | three lines: "View on GitHub" and "YouTube", "Facebook" and "Latest release", "Read the docs" |
| 320 pixels wide | the same three lines, with slightly smaller buttons (a style for windows up to 370 pixels; without it each button had a line of its own) |

## Changed 2027-01-01: links to Jieeo's X account on the site

**Asked by** the user: "can i add the X link to the termos github page too", in the issue
`~/tos-issues/doing/2027-01-01-1222-termos-site-x-link.md`.

### Decision

`site/index.html` links to `https://x.com/Jieeo00` in the three places that link to YouTube and Facebook: a
button with X's logo after "Facebook", and "Jieeo on X" at the end of "More videos:" and of the footer's links.

```
┌────────────────┐ ┌───────────┐ ┌────────────┐ ┌─────┐ ┌────────────────┐ ┌───────────────┐
│ View on GitHub │ │ ▶ YouTube │ │ ⓕ Facebook │ │ 𝕏 X │ │ Latest release │ │ Read the docs │
└────────────────┘ └───────────┘ └────────────┘ └──┬──┘ └────────────────┘ └───────────────┘
                                                   │ 1. a click: the browser opens the link
                                                   ▼
                                           x.com/Jieeo00
```

- **Look:** the logo is black on the button's white, drawn as SVG inside the page like the other two.
- **Spacing:** six buttons were too wide for the page's 880 pixels, and "Read the docs" fell onto a second
  line. Each button's side padding went from 18 to 15 pixels and the gap between buttons from 12 to 10.
- **The README is unchanged:** the user named only the GitHub page, read as the site. Its badges still name
  YouTube and Facebook only.

**Example:** a visitor on a laptop opens `https://termos.ji-eeo.com/`, sees "X" after "Facebook", and clicks it.
The browser opens `https://x.com/Jieeo00`.

### Steps

1. `site/index.html`: the button, the two text links and the spacing. Done.
2. `CLAUDE.md`: where the site links to X. Done.
3. Look at the row on a wide window and at 390 and 320 pixels wide. Done, in Chrome, from the files on this
   machine: one line at 1280 pixels; three lines of two buttons at 390 and at 320.
4. **After the user says to push:** look at the page as it is served. Done: pushed as commit `d530ddf`. GitHub
   Pages' first deployment failed ("Deployment failed, try again later"); the same one, run again, worked, and
   `https://termos.ji-eeo.com/` then served `site/index.html`, byte for byte.
