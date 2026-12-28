# Finding: Jieeo's two addresses, and the links to them on the README and the site

**Date:** 2026-12-29 · **For:** [the plan's change of 2026-12-29](../plans/2026-12-28-videos-on-readme-and-site.md#changed-2026-12-29-links-to-jieeos-youtube-channel-and-facebook-page)

## Question

The user asked for links to "the Jieeo facebook and youtube page" on the README and on the site.

1. **What are the two addresses?** The links are written from them.
2. **Do the links show as meant:** the two badges in the README's row at GitHub's width, and the two links on
   the site at desktop and phone widths, without making the page wider than the window?
3. **For a later day:** the user also asked for the video in drawings (`dist/termos-diagram-reel.mp4`, posted
   today) in place of the recording of `tos chief` on both pages, and took that back after it was built here.
   What did building it show: does that video play in the site's player, and which frame makes the README's
   picture?

## Method

Machine: Linux 6.8.0-155-generic, x86_64. Google Chrome 158.0.8127.107, headless, driven by
`docs/findings/scripts/2026-12-28-chrome_page.py`. ffmpeg 6.1.1, Python 3.12.3 with Pillow 12.3.0, curl 8.5.0.

```bash
# 1. the addresses
curl -A curl "https://www.youtube.com/oembed?url=https://www.youtube.com/watch?v=KpNb1UbvL1o&format=json"
for u in https://www.facebook.com/1044741155391757 https://www.facebook.com/jiee000/ \
         https://www.youtube.com/@Jieeo000 https://www.youtube.com/channel/UCYb_qEbrM_5DTf2eSUx2qtg; do
  curl -s -o /dev/null -A "Mozilla/5.0" -w "%{http_code} %{redirect_url}\n" "$u"; done
# Facebook's own answer about the Page the videos are posted on, with the Page's token (read by the posting
# skill's pages.get_page("jieeo"), never printed):
#   GET https://graph.facebook.com/v19.0/1044741155391757?fields=name,username,link
# 1044741155391757 and UCYb_qEbrM_5DTf2eSUx2qtg are the Page and the channel the posting skills' dry runs name
# for `--page jieeo` and `--channel jieeo`.

# 2. the badges, the README's row, the site
for u in "https://img.shields.io/badge/YouTube-Jieeo-ff0000?logo=youtube&logoColor=white" \
         "https://img.shields.io/badge/Facebook-Jieeo-0866ff?logo=facebook&logoColor=white"; do
  curl -s -w "\n%{http_code}\n" "$u" | grep -o 'aria-label="[^"]*"\|<image\|^[0-9]*$'; done
# the README's badge row and its "tos chief" block, in a page 838 pixels wide as GitHub shows a README
python3 docs/findings/scripts/2026-12-28-chrome_page.py file://<scratch>/readme.html <scratch>/readme 886x900 \
    wait:5 shot:block eval:"<each picture's place, size and link>"
# the site, put together as .github/workflows/pages.yml does, and served from this machine
mkdir _site && cp -r site/. _site/ && cp docs/images/social-preview.png _site/
cd _site && python3 -m http.server 8765 --bind 127.0.0.1 &
for size in 1280x900 390x844 320x700; do
  python3 docs/findings/scripts/2026-12-28-chrome_page.py http://127.0.0.1:8765/ <scratch>/final $size \
      wait:6 eval:"<each player's place, size and video>" eval:"<each link with Jieeo in its words>"; done

# 3. the swap, while it was built (taken back since)
ffprobe -v error -show_entries format=duration -of csv=p=0 dist/termos-diagram-reel.mp4
python3 scripts/demo/poster.py      # with the video in drawings in its list, its frame at 25.5 s
python3 docs/findings/scripts/2026-12-28-chrome_page.py http://127.0.0.1:8765/ <scratch>/play 1280x900 \
    wait:6 scroll:2025 wait:6 shot:second-loaded click:640,450 wait:10 shot:second-playing cookies
```

## Results

### 1. The addresses

| Asked | Answer |
|---|---|
| YouTube, about the video posted today | `"title":"Run Claude Code like a kitchen: tos chief","author_name":"Jieeo","author_url":"https://www.youtube.com/@Jieeo000"` |
| `https://www.youtube.com/@Jieeo000` | `200` |
| `https://www.youtube.com/channel/UCYb_qEbrM_5DTf2eSUx2qtg` | `200` |
| `https://www.facebook.com/1044741155391757` | `301 https://www.facebook.com/jiee000/` |
| Facebook, about the Page, with the Page's token | `200 {'name': 'Jieeo', 'username': 'jiee000', 'link': 'https://www.facebook.com/1044741155391757'}` |
| `https://www.facebook.com/jiee000/`, by curl, not signed in | `200`, but the page's title is `Error`: Facebook shows curl no Page |

The Page's user name is `jiee000` and the channel's handle is `@Jieeo000`: they differ by one letter.

### 2. The links as they show

**The two badges.** img.shields.io answered `200` for each, a picture with a logo in it (`<image`), labelled
`aria-label="YouTube: Jieeo"` and `aria-label="Facebook: Jieeo"`.

**The README's row of badges,** in a page 838 pixels wide (each: left edge, width, link):

```
Latest release                       24  102  https://github.com/hugegene/termos/releases/latest
MIT license                         130   78  LICENSE
Linux and macOS on Apple Silicon    212  226  (none)
Written in Rust                     443   98  (none)
Videos on YouTube: the Jieeo channel 545 111  https://www.youtube.com/@Jieeo000
Videos on Facebook: the Jieeo Page  660  115  https://www.facebook.com/jiee000
```

All six are on one line, 20 pixels high: the last ends at 775, and the text column ends at 862.

**The site,** after the swap was taken back (each player: left, top, width, height, video; then the page's
width and the window's; each link: words, address, left, top, right edge):

```
1280 wide  [[460,559,360,640,"ywo8SPe5G3o"],[460,2155,360,640,"DG4FdkNvbkk"],[1280,1280]]
           [["Jieeo on YouTube","https://www.youtube.com/@Jieeo000",563,1288,675],["Jieeo on Facebook","https://www.facebook.com/jiee000",686,1288,805],
            ["Jieeo on YouTube","https://www.youtube.com/@Jieeo000",748,3510,861],["Jieeo on Facebook","https://www.facebook.com/jiee000",872,3510,991]]
 390 wide  [[16,706,358,636,"ywo8SPe5G3o"],[16,3106,358,636,"DG4FdkNvbkk"],[390,390]]
           [["Jieeo on YouTube",…,118,1498,230],["Jieeo on Facebook",…,241,1498,360],
            ["Jieeo on YouTube",…,174,4975,287],["Jieeo on Facebook",…,164,4975,351]]
 320 wide  [[16,839,288,512,"ywo8SPe5G3o"],[16,3411,288,512,"DG4FdkNvbkk"],[320,320]]
           [["Jieeo on YouTube",…,116,1552,229],["Jieeo on Facebook",…,129,1552,292],
            ["Jieeo on YouTube",…,67,5418,274],["Jieeo on Facebook",…,134,5440,253]]
```

- In the screenshots at 1280 pixels, "More videos: Jieeo on YouTube · Jieeo on Facebook" is one centred line
  under the first video's caption, and the footer reads "github.com/hugegene/termos · Command docs · Releases ·
  tos chief · Jieeo on YouTube · Jieeo on Facebook" on one line.
- At 390 pixels the footer's links take three lines, and "Jieeo on Facebook" breaks after "on". At 320 pixels
  "More videos" takes two lines.
- The players are as large as they were on 2026-12-28 (360×640, 358×636 and 288×512 pixels), and the second
  is the recording again.

### 3. The swap, while it was built

- **The video's length:** `44.500000`. Python's `round(44.5)` is `44`; `int(44.5 + 0.5)` is `45`. `poster.py`
  writes the length on the picture's button with `round`, so the button would say "44 s" beside words that say
  "45 seconds".
- **The picture:** with the frame at 25.5 seconds, `poster.py` wrote
  `termos-diagram-reel-poster.jpg: 720×1280, 110 kB`. The frame shows the caption "A new `tos claude` tab opens
  for each issue", "you", `~/tos-issues` with the issue "Fix the login" waiting, `tos chief`, and a
  `tos claude` tab at work in `~/widgets` and in `~/website`. The drawing ends at 0.81 of the height and the
  waves start at 0.94, so the button fits where it is on the other pictures (its centre at 0.87). The picture of
  the first video came out byte for byte as it is in git.
- **The player:** `www.youtube-nocookie.com/embed/KpNb1UbvL1o` in the site's second place showed the video's
  picture; one click played it in the page. Ten seconds later the screenshot showed the kitchen under the
  caption "One order at a time at each station". `cookies: []`.
- **YouTube's own captions,** which it writes from the sound, were showing in that screenshot: "cooks one order
  at a time. When it's done, the next one starts." Those are the words of the voice-over's third sentence.

## Conclusions

- **The links:** `https://www.youtube.com/@Jieeo000` and `https://www.facebook.com/jiee000`. Both are the
  services' own answers for the channel and the Page the three videos are posted on.
- **They show as meant on this machine:** the README's six badges fit one line at GitHub's width, and the site
  is not wider than the window at 1280, 390 or 320 pixels.
- **If the swap is wanted later,** it is four small changes, all tried here: the video's address in
  `README.md` and `site/index.html`; in `scripts/demo/poster.py` the video in drawings with its frame at 25.5
  seconds, and a half second rounded up; the new picture in `docs/images/`.
- **One sentence of the voice-over is now known to be said as written,** by YouTube's captions. The other ten
  are still not checked: Claude can't hear the video.
- **Still unknown:**
  - how the badges and the links look as GitHub and GitHub Pages serve them, because nothing is pushed yet;
  - how Facebook shows the Page to a visitor who is not signed in. Facebook showed curl an error page, as it
    does to programs, and no browser was signed in here.
