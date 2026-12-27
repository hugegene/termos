# Finding: the two YouTube videos, played in a page of ours and shown as pictures in the README

**Date:** 2026-12-28 · **For:** [the plan that puts the two videos where the two demo GIFs were](../plans/2026-12-28-videos-on-readme-and-site.md) ·
**Follows:** [how a video shows on the README on GitHub and on the site](2026-12-27-video-on-readme-and-site.md),
which was about the video files; this one is about their links on YouTube

The two videos are `https://www.youtube.com/shorts/ywo8SPe5G3o` (termos as the workspace for Claude Code,
53.9 seconds) and `https://www.youtube.com/shorts/DG4FdkNvbkk` (`tos chief`, 47.1 seconds). Both are upright,
1080×1920 pixels.

## Question

1. **Does each video play inside another page,** in an upright frame, and from which address? The site's
   design depends on it. The issue named `https://www.youtube.com/embed/<id>` and said it was not tried.
2. **Which address puts cookies on the visitor's browser?** YouTube has a second address for the same player,
   `https://www.youtube-nocookie.com/embed/<id>`. Which one the site uses depends on it.
3. **Which pictures of each video does YouTube offer?** Whether the README shows YouTube's picture or one we
   make depends on it.
4. **How big is a picture of our own,** as JPEG and as PNG? Its file format depends on it.
5. **Do the changed site and README look and work as planned** when a browser loads them?

## Method

Machine: Linux 6.8.0-155-generic, x86_64, 16 cores. Google Chrome 158.0.8127.107, headless, driven by
`docs/findings/scripts/2026-12-28-chrome_page.py` (it needs the Python package `websocket-client`; Chrome
starts with an empty profile each time, sound off). ffmpeg 6.1.1, Python 3.12.3 with Pillow 12.3.0, curl 8.5.0.

```bash
# 1. YouTube's own answer about embedding, then the players in a test page, served from this machine
for id in ywo8SPe5G3o DG4FdkNvbkk; do
  curl -A curl "https://www.youtube.com/oembed?url=https://www.youtube.com/watch?v=$id&format=json"; done
cd <scratch>/embed-test && python3 -m http.server 8765 --bind 127.0.0.1 &
python3 docs/findings/scripts/2026-12-28-chrome_page.py http://127.0.0.1:8765/ <scratch>/t 800x760 \
    wait:8 shot:loaded click:200,380 click:580,380 wait:9 shot:playing

# 2. the same page with both players from one address, then from the other
python3 docs/findings/scripts/2026-12-28-chrome_page.py http://127.0.0.1:8765/nocookie.html <scratch>/n 800x760 \
    wait:8 cookies click:200,380 click:580,380 wait:8 shot:playing cookies
python3 docs/findings/scripts/2026-12-28-chrome_page.py http://127.0.0.1:8765/cookie.html <scratch>/c 800x760 \
    wait:8 cookies click:200,380 click:580,380 wait:8 shot:playing cookies

# 3. YouTube's pictures
for id in ywo8SPe5G3o DG4FdkNvbkk; do for t in maxresdefault hqdefault oardefault hq720 sddefault; do
  curl -A curl -o yt-$id-$t.jpg -w "$id $t %{http_code} %{size_download}\n" https://i.ytimg.com/vi/$id/$t.jpg
done; done                                   # then each file's size in pixels, with Pillow

# 4. our pictures
python3 scripts/demo/poster.py               # JPEG, quality 88; the same two pictures saved as PNG to compare

# 5. the site, put together as .github/workflows/pages.yml does, and served from this machine
mkdir _site && cp -r site/. _site/ && cp docs/images/social-preview.png _site/
cd _site && python3 -m http.server 8765 --bind 127.0.0.1 &
IFRAMES='JSON.stringify([...document.querySelectorAll("iframe")].map(f=>{const r=f.getBoundingClientRect();
  return [Math.round(r.x),Math.round(r.y+scrollY),Math.round(r.width),Math.round(r.height)]})
  .concat([[document.documentElement.scrollWidth, innerWidth]]))'
python3 docs/findings/scripts/2026-12-28-chrome_page.py http://127.0.0.1:8765/ <scratch>/desktop 1280x900 \
    wait:8 shot:top shot:whole+full eval:"$IFRAMES"
python3 docs/findings/scripts/2026-12-28-chrome_page.py http://127.0.0.1:8765/ <scratch>/play 1280x900 \
    wait:6 scroll:400 wait:1 click:640,479 wait:9 shot:first \
    scroll:1950 wait:6 shot:second-loaded click:640,492 wait:9 shot:second-playing cookies
python3 docs/findings/scripts/2026-12-28-chrome_page.py http://127.0.0.1:8765/ <scratch>/phone 390x844 \
    wait:6 shot:top eval:"$IFRAMES"
python3 docs/findings/scripts/2026-12-28-chrome_page.py http://127.0.0.1:8765/ <scratch>/narrow 320x700 \
    wait:5 eval:"$IFRAMES"
#    the README: its two changed blocks, copied as they are into a page 838 pixels wide with GitHub's fonts,
#    with the two pictures beside it, and a screenshot of that page
```

The test page of steps 1 and 2 (`nocookie.html` and `cookie.html` are the same with both players from one
address):

```html
<style>iframe { width: 360px; aspect-ratio: 9/16; border: 1px solid #333; display: block }</style>
<iframe src="https://www.youtube.com/embed/ywo8SPe5G3o"
  allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
  referrerpolicy="strict-origin-when-cross-origin" allowfullscreen></iframe>
<iframe src="https://www.youtube-nocookie.com/embed/DG4FdkNvbkk" … the same attributes …></iframe>
```

## Results

### 1. Both videos play inside a page, from either address

YouTube's answer for each video was `200`, with the player's HTML (trimmed):

```
{"title":"Claude Code writes a plan. termos opens it right beside it.","author_name":"Jieeo", …
 "html":"<iframe width=\"200\" height=\"113\" src=\"https://www.youtube.com/embed/ywo8SPe5G3o?feature=oembed\" frameborder=\"0\"
  allow=\"accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share\"
  referrerpolicy=\"strict-origin-when-cross-origin\" allowfullscreen title=\"…\"></iframe>"}
{"title":"Hand Claude Code your tasks and pull requests: tos chief","author_name":"Jieeo", … the same, with DG4FdkNvbkk …}
```

In the test page, 8 seconds after loading, each 360×640 frame showed a picture of its video, filling the frame
edge to edge, with the video's title, the channel's name "Jieeo" and YouTube's red play button. 9 seconds
after a click on each, both showed a later moment of the video ("Its plan opens beside it, in the docs pane";
"`tos chief start`: its poller watches one folder for issues"), so both were playing.

The player had two looks in these runs, for the same address: the usual one, and one with a "Shorts" mark, a
sound button, "Like" and "Share". Which one appears is YouTube's choice.

### 2. Cookies

```
== only youtube-nocookie.com
cookies: []                                   8 s after the page loaded
cookies: []                                   8 s after a click on each player; both were playing
== only youtube.com
cookies: ['.youtube.com VISITOR_INFO1_LIVE', '.youtube.com VISITOR_PRIVACY_METADATA', '.youtube.com YSC',
          '.youtube.com __Secure-ROLLOUT_TOKEN', '.youtube.com __Secure-YNID']        8 s after the page loaded
cookies: … the same five …                    8 s after a click on each player
```

Only cookies were listed, not what else a browser can store for a site.

### 3. YouTube's pictures of each video

```
ywo8SPe5G3o maxresdefault 200 72370     1280×720
ywo8SPe5G3o hqdefault     200 10745     480×360
ywo8SPe5G3o oardefault    200 127672    1080×1920
ywo8SPe5G3o hq720         200 72370     1280×720
ywo8SPe5G3o sddefault     200 35959     640×480
DG4FdkNvbkk maxresdefault 200 88714     1280×720
DG4FdkNvbkk hqdefault     200 13081     480×360
DG4FdkNvbkk oardefault    200 164885    1080×1920
DG4FdkNvbkk hq720         200 88714     1280×720
DG4FdkNvbkk sddefault     200 48444     640×480
```

- `oardefault.jpg` is the upright one. The wide ones show the same frame in the middle, with blurred sides.
- The frame is from the middle of each video: "↓ moves down: each file previewed as you pass" over the finder's
  preview of a picture, and "Issues for all your repositories go in that folder" over an issue file.
- None has a play button drawn on it.

### 4. Our own pictures

```
docs/images/termos-reel-poster.jpg: 720×1280, 136 kB, the frame at 2.5 s of termos-reel.mp4 (53.9 s long)
docs/images/termos-chief-reel-poster.jpg: 720×1280, 118 kB, the frame at 5.0 s of termos-chief-reel.mp4 (47.1 s long)
```

| Picture | JPEG, quality 88 | PNG |
|---|---|---|
| `termos-reel-poster` | 136,170 bytes | 549,197 bytes |
| `termos-chief-reel-poster` | 117,503 bytes | 495,427 bytes |

Running `poster.py` twice gave the same bytes.

### 5. The changed site and README, loaded from this machine

**The site.** Each line is a player's left edge, its top from the top of the page, its width and its height,
in pixels; the last pair is the page's width and the window's:

```
1280×900:  [[460,559,360,640],[460,2122,360,640]]
390×844:   [[16,706,358,636],[16,3073,358,636],[390,390]]
320×700:   [[16,839,288,512],[16,3356,288,512],[320,320]]
```

- The players are centred, and upright at every width. The page is never wider than the window.
- A click on the first player played the companion video in the page. The second player was still empty in a
  screenshot of the whole page taken without scrolling; 6 seconds after scrolling to it, it showed the video's
  picture, and a click played the `tos chief` video in the page.
- `cookies: []` after both had played.

**The README.** In the page that stands in for GitHub, each picture is 360×640 pixels, centred, with
"▶ Watch the video on YouTube (54 seconds, with a voice-over)" under it. The four links, in order:

```
https://www.youtube.com/shorts/ywo8SPe5G3o   (the first picture)     https://www.youtube.com/shorts/ywo8SPe5G3o   (its line)
https://www.youtube.com/shorts/DG4FdkNvbkk   (the second picture)    https://www.youtube.com/shorts/DG4FdkNvbkk   (its line)
```

## Conclusions

- **The site can play both videos in the page,** in an upright frame of 360×640 pixels, from either address.
  The plan uses `www.youtube-nocookie.com`: no cookies, where `www.youtube.com` set five before any click.
- **The README gets pictures of our own.** YouTube's pictures are from the middle of each video and have no
  play button; ours show the opening scene, which names the video, and a "Watch on YouTube" button.
- **JPEG:** a quarter of the PNG's size, 254 kB for the two together.
- **The second player costs nothing until the visitor scrolls near it,** because of `loading="lazy"`.
- **Still unknown:**
  - How GitHub and GitHub Pages serve the two pages. Nothing is pushed yet, so both were looked at from this
    machine only. That GitHub keeps `<p align="center">`, `<a>` and `<img width>` in a README is not measured
    here: the README's first line has used `<a href><img width="96"></a>` since before this change.
  - A real phone. The phone widths above are a desktop Chrome with a narrow window.
  - How heavy the YouTube player is to load. Not measured.
