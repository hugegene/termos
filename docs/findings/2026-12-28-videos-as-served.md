# Finding: the two videos on the README and on the site, as GitHub serves them after the push

**Date:** 2026-12-28 · **For:** [the plan that puts the two videos where the two demo GIFs were](../plans/2026-12-28-videos-on-readme-and-site.md),
its last step · **Follows:** [the same pages loaded from this machine, before the push](2026-12-28-youtube-videos-on-readme-and-site.md),
which left this open

## Question

The change was pushed to `main` as commit `548b8e8`. Whether the plan is done depends on four things, which
could only be looked at after the push:

1. **Does `https://termos.ji-eeo.com/` serve the new page,** and does each of the two videos play in it?
2. **Does `https://github.com/hugegene/termos` show the two pictures** where the two GIFs were, and does one
   click on each open its video on YouTube? GitHub rewrites a README's HTML, so this was not certain.
3. **Is `demo-short.gif` gone from the site,** now that `.github/workflows/pages.yml` no longer copies it in?
4. **Does the guide, `docs/chief.md`, link to the video** as GitHub shows it?
5. **Can the README play a video in place after all?** The user asked, after the push: "README.md cannot play
   the video embedded?" Whether the README's pictures could be players depends on what GitHub keeps of one.

## Method

Machine and programs as in [the finding before the push](2026-12-28-youtube-videos-on-readme-and-site.md):
Google Chrome 158.0.8127.107, headless, with an empty profile each time, driven by
`docs/findings/scripts/2026-12-28-chrome_page.py`; curl 8.5.0; `gh` 2.45.0.

```bash
git push origin main                                   # 6987e0c..548b8e8, at 00:21 on 2026-12-28 (16:21 UTC on 2026-12-27)
gh run list --repo hugegene/termos --limit 5           # 20 seconds later

# 1. and 3. the site
curl -A curl https://termos.ji-eeo.com/ | cmp - site/index.html
curl -A curl -o /dev/null -w "%{http_code}\n" https://termos.ji-eeo.com/demo-short.gif
curl -A curl -o /dev/null -w "%{http_code}\n" https://termos.ji-eeo.com/social-preview.png
IFRAMES='JSON.stringify([location.href].concat([...document.querySelectorAll("iframe")].map(f=>{
  const r=f.getBoundingClientRect();return [f.src,Math.round(r.x),Math.round(r.y+scrollY),Math.round(r.width),Math.round(r.height)]})))'
python3 docs/findings/scripts/2026-12-28-chrome_page.py https://termos.ji-eeo.com/ <scratch>/site 1280x900 \
    wait:7 shot:top eval:"$IFRAMES" scroll:400 wait:1 click:640,479 wait:9 shot:first-playing \
    scroll:1950 wait:6 click:640,492 wait:9 shot:second-playing cookies

# 2. the README on GitHub
curl -A curl https://github.com/hugegene/termos > github.html
grep -o '<a href="https://www.youtube.com/shorts/[^"]*"[^>]*>' github.html
grep -o '<img src="[^"]*poster.jpg"[^>]*width="[0-9]*"' github.html
PICTURES='JSON.stringify([...document.querySelectorAll("img[src*=poster]")].map(i=>{const r=i.getBoundingClientRect();
  return [i.src,Math.round(r.x),Math.round(r.y+scrollY),Math.round(r.width),Math.round(r.height),i.naturalWidth,i.closest("a").href]}))'
python3 docs/findings/scripts/2026-12-28-chrome_page.py https://github.com/hugegene/termos <scratch>/github 1280x1000 \
    wait:8 eval:"$PICTURES"
python3 docs/findings/scripts/2026-12-28-chrome_page.py https://github.com/hugegene/termos <scratch>/github 1280x1000 \
    wait:8 scroll:1300 wait:2 shot:top-picture scroll:3470 wait:2 shot:chief-picture \
    scroll:1300 wait:1 click:484,500 wait:10 eval:'location.href' shot:after-click-1
python3 docs/findings/scripts/2026-12-28-chrome_page.py https://github.com/hugegene/termos <scratch>/github 1280x1000 \
    wait:8 scroll:3470 wait:2 click:484,500 wait:10 eval:'location.href' shot:after-click-2

# 4. the guide
curl -A curl https://github.com/hugegene/termos/blob/main/docs/chief.md | grep -o 'href="https://www.youtube.com/shorts/[^"]*"'

# 5. GitHub's own Markdown renderer, given three ways of writing a video (no login; nothing is stored)
curl -A curl -X POST -H "Accept: application/vnd.github+json" https://api.github.com/markdown -d @md-test.json
```

`md-test.json` holds `{"mode": "gfm", "context": "hugegene/termos", "text": …}`, with this text:

```
<iframe src="https://www.youtube.com/embed/ywo8SPe5G3o" width="360" height="640"></iframe>

<video src="https://termos.ji-eeo.com/example.mp4" controls></video>

https://www.youtube.com/shorts/ywo8SPe5G3o
```

## Results

### The deploy

```
completed  success  README and site: the two videos take the place of the two demo GIFs, …  Pages  main  push  52136811624  20s
```

### 1. and 3. The site

```
the served page and site/index.html: the same, byte for byte (16,352 bytes)
https://termos.ji-eeo.com/demo-short.gif        404
https://termos.ji-eeo.com/social-preview.png    200
["https://termos.ji-eeo.com/",
 ["https://www.youtube-nocookie.com/embed/ywo8SPe5G3o",460,559,360,640],
 ["https://www.youtube-nocookie.com/embed/DG4FdkNvbkk",460,2122,360,640]]
cookies: []
```

- 9 seconds after a click on the first player, it showed "Its plan opens beside it, in the docs pane", a
  moment a few seconds into the companion video: it was playing, in the page.
- 9 seconds after a click on the second player, it showed "`tos chief start`: its poller watches one folder
  for issues", a moment a few seconds into the `tos chief` video: it was playing, in the page.
- No cookies after both had played.

### 2. The README on GitHub

The HTML GitHub serves (the pictures' `alt` words left out):

```
<a href="https://www.youtube.com/shorts/ywo8SPe5G3o" rel="nofollow">        (twice: the picture, and the line under it)
<a href="https://www.youtube.com/shorts/DG4FdkNvbkk" rel="nofollow">        (twice)
<img src="/hugegene/termos/raw/main/docs/images/termos-reel-poster.jpg" width="360"
<img src="/hugegene/termos/raw/main/docs/images/termos-chief-reel-poster.jpg" width="360"
```

In Chrome, each line is a picture's address, its left edge, its top from the top of the page, its width and
height as shown, the width of the file, and where a click on it goes:

```
[["https://github.com/hugegene/termos/raw/main/docs/images/termos-reel-poster.jpg",304,1507,360,640,720,"https://www.youtube.com/shorts/ywo8SPe5G3o"],
 ["https://github.com/hugegene/termos/raw/main/docs/images/termos-chief-reel-poster.jpg",304,3678,360,640,720,"https://www.youtube.com/shorts/DG4FdkNvbkk"]]
```

- Both pictures show, 360×640 pixels, centred in the README, each with "▶ Watch the video on YouTube" and its
  length under it. The first is under the opening paragraph, above the install command; the second is under
  the two bullets of "tos chief", above `tos chief init`.
- After one click on the first picture, the browser's address was
  `https://www.youtube.com/shorts/ywo8SPe5G3o`, and YouTube was playing the companion video, titled
  "Claude Code writes a plan. termos opens it right beside it."
- After one click on the second picture, the address was `https://www.youtube.com/shorts/DG4FdkNvbkk`, and
  YouTube was playing the `tos chief` video, titled "Hand Claude Code your tasks and pull requests: tos chief".
- The served page has no `<img>` of `demo-short.gif` or `chief-demo.gif`. The name `demo-short.gif` is still
  there as words, in the "Development" section.

### 4. The guide

```
href="https://www.youtube.com/shorts/DG4FdkNvbkk"
```

### 5. What GitHub keeps of a video written into Markdown

```
&lt;iframe src="https://www.youtube.com/embed/ywo8SPe5G3o" width="360" height="640"&gt;&lt;/iframe&gt;
<p dir="auto"></p>
<p dir="auto"><a href="https://www.youtube.com/shorts/ywo8SPe5G3o" rel="nofollow">https://www.youtube.com/shorts/ywo8SPe5G3o</a></p>
status: 200
```

- The YouTube player (`<iframe>`) comes back as text: a reader would see the tag's letters, not a player.
- The `<video>` tag is removed: an empty paragraph is left.
- The YouTube link alone on a line stays a plain link. GitHub does not turn it into a player.

## Conclusions

- **All four places show the videos as served.** The site plays each video in the page; the README shows each
  as a picture, and one click opens it on YouTube. The plan's last step is done.
- **GitHub kept the README's HTML** as written: the centring, the links and the pictures' width. It added
  `rel="nofollow"` to the links and rewrote the pictures' addresses to the repository's.
- **`https://termos.ji-eeo.com/demo-short.gif` now answers 404.** Nothing in this repository links to that
  address. A page elsewhere that showed the GIF from there, if there is one, shows nothing now. The file is
  still at `https://raw.githubusercontent.com/hugegene/termos/main/docs/images/demo-short.gif`.
- **A README can't play a YouTube video in place.** GitHub's renderer turns the player into text, removes a
  `<video>` tag and leaves a YouTube link a link. The one form GitHub plays in a README is the video file
  uploaded to GitHub as an attachment, its link alone on a line
  ([measured on another repository's README on 2026-12-27](2026-12-27-video-on-readme-and-site.md)): a
  player that waits for a click, starts silent, does not loop and is at most 640 pixels high. That would be
  the file, not the YouTube link.
- **Still unknown:** a real phone, and how heavy the YouTube player is to load, as before the push. Also
  whether an uploaded video's link shows a player in *this* README: nothing was uploaded.
