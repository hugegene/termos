# Finding: how a video shows on the README on GitHub and on the site

**Date:** 2026-12-27 · **For:** the issue that replaces `docs/images/demo-short.gif` and
`docs/images/chief-demo.gif` with the two marketing videos
(`~/tos-issues/todo/2026-12-27-2211-termos-replace-demo-gifs-with-videos.md`) · **The videos:**
[how they were made](2026-12-27-reel-finder-command-and-chief-issues-first.md)

## Question

The user asked: "are you able to replace both gifs on README and github page with video links and they will
show as video?" The plan of that replacement depends on:

1. **In which form does GitHub show a video in a README as a player,** and what does the player do?
2. **Do the two videos fit GitHub's limits?**
3. **Can the upload be done from this machine's command line?**
4. **How do the README and the site show the two GIFs today?**

## Method

```bash
# 1. a public README that has videos, as GitHub serves it, and its source
curl -A curl https://github.com/tiann/video-test | grep -o '<video[^>]*>'
curl -A curl https://raw.githubusercontent.com/tiann/video-test/HEAD/README.md
# 2. GitHub's documentation, read on 2026-12-27:
#    https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/attaching-files
#    https://docs.github.com/en/github-cli/github-cli/attaching-files-with-github-cli
ls -l dist/termos-reel.mp4 dist/termos-chief-reel.mp4
# 3.
gh --version; gh issue comment --help | grep -i attach
# 4.
grep -n "gif" README.md site/index.html .github/workflows/pages.yml
```

## Results

### 1. A video in a README

The README's source has the link of a file uploaded to GitHub, on a line of its own:

```
https://user-images.githubusercontent.com/5617868/194554417-eb8fdb4e-6678-49fd-a49b-5f3587b52e3b.mp4
```

The page GitHub serves has, in its place (the address shortened):

```
<video src="https://private-user-images.githubusercontent.com/…mp4?jwt=…" data-canonical-src="…"
  controls="controls" muted="muted" class="d-block rounded-bottom-2 border-top width-fit"
  style="max-height:640px; min-height: 200px">
```

- Both of that README's videos are served as `<video>` elements: one written as a bare link, one as
  `[demo](link)` alone on its line.
- The element has `controls` and `muted`, and neither `autoplay` nor `loop`. It is at most 640 pixels high.
- GitHub's documentation for its command line says a video's link "renders as a player" when it is alone in
  its paragraph, and "renders as a link instead" inside a sentence. Neither page of the documentation
  mentions a README.
- A guide found by a web search labels `<video src="example-video.mp4">`, a file of the repository, as not
  working in a README. **Not tested here.**

### 2. GitHub's limits for uploaded files

| | GitHub's documentation | The two videos |
|---|---|---|
| Size of a video | 10 MB for a repository on a free plan, 100 MB on a paid plan | 8,891,818 bytes (8.9 MB) and 7,669,074 bytes (7.7 MB) |
| Kind of file | `.mp4`, `.mov`, `.webm` | `.mp4` |
| Codec | "we recommend using H.264 for greatest compatibility" | H.264, with AAC sound |

### 3. Uploading from the command line

- GitHub's documentation: `gh issue comment NUMBER --attach FILE` (and the same option on `gh issue create`,
  `gh issue edit`, `gh pr create`, `gh pr edit`, `gh pr comment`) uploads the file and writes its link into
  the body. It takes videos. "You need push access to the repository to attach files."
- This machine: `gh version 2.45.0 (2025-07-18 Ubuntu 2.45.0-1ubuntu0.3)`. `gh issue comment --help` has no
  `--attach`.

### 4. The GIFs today

| GIF | README | Site |
|---|---|---|
| `docs/images/demo-short.gif` (761,212 bytes, 832×630) | `README.md:17`, a Markdown image | `site/index.html:158`, `<img src="demo-short.gif">`; `.github/workflows/pages.yml:36` copies the file into the site when it deploys |
| `docs/images/chief-demo.gif` (966,743 bytes, 832×662) | `README.md:79`, a Markdown image that links to `docs/chief.md` | `site/index.html:196`, `<img>` loaded from `raw.githubusercontent.com` |

## Conclusions

- **The site: yes, in any form we choose.** It is our own HTML, so a `<video>` element plays, and it can start
  by itself, silent and looping, as the GIF does. The files have to be where the site can load them: in git,
  copied in by `pages.yml` as `demo-short.gif` is (16.6 MB more in the repository, and again each time a video
  is made again), or loaded from GitHub's link for the uploaded file (**not tested** from another site).
- **The README: yes, in one form.** Each video is uploaded to GitHub as an attached file, and the README has
  that file's link alone on a line. GitHub then shows a player. Both videos are under the 10 MB limit.
- **The player is not a GIF.** It waits for a click, starts silent, does not loop, and is at most 640 pixels
  high: the upright videos, 1080×1920, would show at 360×640.
- **The upload is the one step that can't be done from this machine as it is.** Its `gh` has no `--attach`.
  The ways left: a newer `gh` (the option belongs to commands that write an issue, a pull request or a
  comment, so the upload leaves one of those behind), or dragging the two files into a comment box on
  github.com, which gives the two links without posting anything.
- **Still unknown:** whether GitHub shows the player for a link written this way in *this* README until it is
  pushed and looked at as served; whether a file of the repository can be played in a README (a guide says
  no).
