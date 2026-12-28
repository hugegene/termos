# Finding: the links to Jieeo on the README and the site, as GitHub serves them after the push

**Date:** 2026-12-29 · **For:** [the plan's change of 2026-12-29](../plans/2026-12-28-videos-on-readme-and-site.md#changed-2026-12-29-links-to-jieeos-youtube-channel-and-facebook-page) ·
**After:** [the same links on this machine, before the push](2026-12-29-jieeo-links-on-readme-and-site.md)

## Question

The earlier finding left two things unknown, and the plan's last step asks for the first:

1. Do the two badges on the README and the two links on the site show as meant, as GitHub and GitHub Pages
   serve them?
2. How does Facebook show the Jieeo Page to a visitor who is not signed in? A link to a page that only shows an
   error would be worse than no link.

## Method

Machine and programs as in the earlier finding (Google Chrome 158.0.8127.107, headless, a new empty profile
each time, so signed in nowhere). The push was `8888c22..e3669b5` to `main` of `hugegene/termos`, at 16:37 UTC.

```bash
gh run list --repo hugegene/termos --limit 4 --json name,status,conclusion,headSha   # every 10 s, until Pages is done
curl -s https://termos.ji-eeo.com/ -o served.html && cmp served.html site/index.html
python3 docs/findings/scripts/2026-12-28-chrome_page.py https://termos.ji-eeo.com/ <scratch>/site 1280x900 \
    wait:6 eval:"<each link with Jieeo in its words, then the page's width and the window's>" scroll:820 wait:1 shot:more-videos
python3 docs/findings/scripts/2026-12-28-chrome_page.py https://github.com/hugegene/termos <scratch>/github 1280x1000 \
    wait:8 eval:"<the README's pictures named Jieeo or Rust: place, size, loaded width, link>"
python3 docs/findings/scripts/2026-12-28-chrome_page.py https://github.com/hugegene/termos <scratch>/github 1280x700 \
    wait:8 scroll:1130 wait:2 shot:badges
python3 docs/findings/scripts/2026-12-28-chrome_page.py https://www.facebook.com/jiee000 <scratch>/facebook 1280x900 \
    wait:9 eval:"document.title" shot:page
python3 docs/findings/scripts/2026-12-28-chrome_page.py https://www.youtube.com/@Jieeo000 <scratch>/youtube 1280x900 \
    wait:9 eval:"document.title" shot:page
```

## Results

**The deployment.** 30 seconds after the push: `Pages completed success` for the commit `e3669b5`.

**The site.** `curl` got `200`, 16,655 bytes, and `cmp` found it the same as `site/index.html`, byte for byte.
In Chrome, at 1280 pixels wide (each link: words, address, left, top; then the page's width and the window's):

```
[["Jieeo on YouTube","https://www.youtube.com/@Jieeo000",563,1288],["Jieeo on Facebook","https://www.facebook.com/jiee000",686,1288],
 ["Jieeo on YouTube","https://www.youtube.com/@Jieeo000",748,3510],["Jieeo on Facebook","https://www.facebook.com/jiee000",872,3510],[1280,1280]]
```

The same places as on this machine before the push.

**The README on GitHub** (each picture: left, top, width, height, the width it loaded with, its link):

```
["Written in Rust",484,1309,98,20,98,"https://camo.githubusercontent.com/…"]
["Videos on YouTube: the Jieeo channel",586,1309,111,20,111,"https://www.youtube.com/@Jieeo000"]
["Videos on Facebook: the Jieeo Page",701,1309,115,20,115,"https://www.facebook.com/jiee000"]
```

In the screenshot the six badges are on one line under the title: release v0.4.24, license MIT, runs on
Linux · macOS (Apple Silicon), written in Rust, then "YouTube | Jieeo" in red with YouTube's mark and
"Facebook | Jieeo" in blue with Facebook's.

**The two pages the links open,** in a browser that is signed in nowhere:

| Address | The page's title | What the screenshot shows |
|---|---|---|
| `https://www.facebook.com/jiee000` | `Jieeo \| Singapore Singapore \| Facebook` | The Page, with a box over it: Jieeo's picture, "See more from Jieeo", fields to log in, and a cross to close it. Behind the box the Page's first post is today's Reel: its picture reads "In a kitchen, every order goes on one rail" |
| `https://www.youtube.com/@Jieeo000` | `Jieeo - YouTube` | The channel |

## Conclusions

- **Both pages show the links as meant,** as served. The plan's last step is done.
- **Facebook shows the Page to a visitor who is not signed in,** under a box that asks them to log in and can
  be closed. curl got an error page only because it is a program.
- **Today's Reel is on the Page,** as its first post. That is the first look at the post on Facebook: until now
  only the posting script's answer was read.
- **Not done:** no link was clicked in a page; each link's address was read. The video's sound is still unheard.
