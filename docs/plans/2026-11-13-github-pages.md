# Plan: a GitHub Pages site for termos, featuring the one-line install

**Status:** done (the two demos are YouTube players since 2026-12-28: see **Changed 2026-12-28**, at the end), live at https://termos.ji-eeo.com/ since 2026-12-21, before that at https://hugegene.github.io/termos/,
which now redirects there (see **Changed 2026-12-21** and **Built**, at the end) · **Date:** 2026-11-13 · **Asked by:** the user ("create a github page, feature the one
liner download") · **Part of:** [the marketing plan](2026-11-13-marketing.md) (layer 3, "stay findable")

## Decision

**One page, `site/index.html`, published by a GitHub Actions workflow to `https://hugegene.github.io/termos/`.**
The install line sits at the top, with a copy button. Below it come the 33-second demo GIF, what it replaces, and
links to the repo.

```
 main branch                          GitHub Actions (.github/workflows/pages.yml)         GitHub Pages
┌──────────────────────────┐  1 push  ┌────────────────────────────────────────────┐ 3 ┌──────────────────────────┐
│ site/index.html          │ ───────▶ │ checkout; copy site/ and two images into   │ ─▶│ hugegene.github.io/termos│
│ site/robots.txt, sitemap │          │ _site/; 2 upload it as the Pages artifact;  │   │  index.html, GIF, PNG    │
│ docs/images/demo-short.gif│         │ deploy                                      │   └──────────────────────────┘
│ docs/images/social-preview.png│     └────────────────────────────────────────────┘
└──────────────────────────┘
```

**What the page holds, top to bottom:**
- **Hero:** "termos", "a terminal OS", "Drop all desktop apps, use tos.", the install line with **Copy**, and the
  systems it runs on.
- **The demo:** the 33-second GIF from the README.
- **Quick start:** `tos`, then `Ctrl+t` `f` for the finder, and `Ctrl+s` / `Ctrl+e` in the editor.
- **Instead of…:** the README's table, shortened.
- **Three features:** sessions that come back after a reboot; a terminal file finder with previews; AI agents side
  by side, with prbot.
- **Links:** GitHub, the README, the command docs, releases, prbot. A footer with the MIT licence.

**For search engines:**
- the `<title>` "termos: a terminal OS and terminal workspace", and a meta description with all three phrases
- Open Graph tags, with the social-preview image
- a canonical URL, a `sitemap.xml` and a `robots.txt`
- schema.org `SoftwareApplication` data

The site is also set as the repo's homepage.

**Changed 2026-11-13 (the user's request):**
- **A light page:** Catppuccin Latte, the light version of the terminal's Mocha colours. The install box stays
  dark (Mocha), like a terminal, so it stands out as the thing to copy. The demo GIFs sit in dark frames with a
  soft shadow.
- **prbot:** a section "Extend it: prbot, a pull-request poller". It says extensions are ordinary programs that
  drive tos through its CLI, and shows prbot's demo GIF, loaded from
  `raw.githubusercontent.com/hugegene/prbot/main/docs/demo.gif` (as the README does), so it follows prbot's
  repo. It links to prbot and to `docs/cli.md`. The "AI agents" card links to the section.

## Options considered

- **Pages from `/docs` on `main`:** no workflow needed, but it would publish all of `docs/` (plans, findings, CLI
  pages) as a Jekyll site, with the page buried among them.
- **A `gh-pages` branch:** a second history to keep in step, and the images copied into it by hand.
- **A workflow deploying `site/` (chosen):** the page lives next to the code. The GIF and image are copied from
  `docs/images/` at deploy time, so they're never stored twice. Pushes that don't touch them don't redeploy. On a
  public repo, Pages and Actions are free.
- **A static-site generator** (Hugo, Zola): too much for one page. It's plain HTML and CSS, with a few lines of JS
  for the copy button and no outside requests.

## Steps

1. `site/index.html`, `site/robots.txt`, `site/sitemap.xml`. Check them in headless Chrome at desktop and phone
   widths.
2. `.github/workflows/pages.yml`: on pushes to `main` touching `site/**`, the two images or itself, and by hand.
3. Turn on Pages with the "GitHub Actions" source, as `hugegene`:
   `gh api -X POST repos/hugegene/termos/pages -f build_type=workflow`.
4. Commit, push, and watch the deploy. Fetch the live page and check its title, its `og:image` and the GIF.
5. Set the repo's homepage to the site (`gh repo edit --homepage`), which shows beside the description.
6. *(user, optional)* Add the site to Google Search Console and submit `sitemap.xml`.
7. `CLAUDE.md`: add `site/` to the layout.

## Built (2026-11-13)

- **Turned on:** Pages with the "GitHub Actions" source (`gh api -X POST repos/hugegene/termos/pages -f
  build_type=workflow`, as `hugegene`).
- **Deployed:** pushing `3333ee5` ran the `Pages` workflow; its `deploy` job succeeded.
- **Checked:** the live site, with curl:

  ```
  200 text/html 12767B          /termos/        <title>termos: a terminal OS and terminal workspace</title>
  200 image/gif 784214B         /termos/demo-short.gif
  200 image/png 220014B         /termos/social-preview.png   (the og:image)
  200 text/plain 78B            /termos/robots.txt
  200 application/xml 213B      /termos/sitemap.xml
  ```

  The page contains the install line, `…/releases/latest/download/install.sh | sh`.
- **Layout:** checked in headless Chrome at 1280 and 390 pixels wide.
  - The first try cut off `| sh` on desktop and touched the screen edges on a phone, because the hero's
    `padding` shorthand cancelled the page container's side padding.
  - Fixed: the box is wider, with 14 px text; on a phone the command wraps and the margins are 16 px.
- **The repo's homepage** is set to the site.
- **Not done (user):** Google Search Console and submitting `sitemap.xml`. Not checked: the copy button in a real
  browser; headless Chrome can't use the clipboard.


## Changed 2026-12-21: the custom domain termos.ji-eeo.com

**Decision:** the site's address is now **`https://termos.ji-eeo.com/`**, at the root of the domain rather than under
`/termos/`. The user asked for it ("the github page can i use my own domain").
- The user set it up:
  - a Cloudflare `CNAME termos → hugegene.github.io` record, DNS only
  - the domain's verification TXT record
  - the repo's Pages **Custom domain** and **Enforce HTTPS**
- The repo now names the new address everywhere the old one was: the page's canonical URL, `og:url`, `og:image`
  and schema.org `url`, `robots.txt`, `sitemap.xml`, the comment in `pages.yml`, `CLAUDE.md`, and the repo's homepage.
- Checked first in [the custom-domain finding](../findings/2026-12-21-custom-domain.md). The new domain serves the
  site with an approved certificate, and the old URL returns a 301 to it.

```
 browser                        Cloudflare DNS (ji-eeo.com)            GitHub Pages
┌─────────┐ 1 termos.ji-eeo.com? ┌──────────────────────────────┐
│         │ ───────────────────▶ │ termos CNAME                 │
│         │ ◀─────────────────── │   hugegene.github.io         │
│         │ 2 185.199.108–111.153│ (DNS only: not proxied)      │
│         │                      └──────────────────────────────┘
│         │ 3 GET / , Host: termos.ji-eeo.com                    ┌────────────────────────────┐
│         │ ───────────────────────────────────────────────────▶ │ custom domain of           │
│         │ ◀─────────────────────────────────────────────────── │ hugegene/termos → _site/   │
└─────────┘ 4 index.html, demo-short.gif (relative paths)        │ hugegene.github.io/termos/ │
                                                                 │   → 301 termos.ji-eeo.com/ │
                                                                 └────────────────────────────┘
```

**Unchanged:**
- **The workflow needs no `CNAME` file:** for a GitHub Actions deployment, GitHub takes the domain from the
  repo's Pages setting.
- **The install line:** it still downloads from `github.com/hugegene/termos/releases/latest/download/install.sh`.
- **The page's images:** `demo-short.gif` uses a relative path, so it works at the domain's root.
- The 2026-11-13 lines in the marketing plan and in **Built** below stay as they were: they record what was true
  then.

**Steps:**
1. Replace `https://hugegene.github.io/termos/` with `https://termos.ji-eeo.com/` in `site/index.html` (4 places),
   `site/robots.txt`, `site/sitemap.xml`, the comment in `.github/workflows/pages.yml` and `CLAUDE.md`.
2. Set the repo's homepage: `GH_TOKEN=$(gh auth token --user hugegene) gh repo edit hugegene/termos --homepage
   https://termos.ji-eeo.com/`.
3. Commit on `main`. Pushing (the user's call) redeploys the site through the `Pages` workflow. Then fetch the live
   page and check its canonical URL and `og:image`.
4. *(user, optional)* In Google Search Console, add `termos.ji-eeo.com` and submit its `sitemap.xml`.

**Built (2026-12-21):**
- Steps 1 and 2 done: the URLs are replaced and the repo's homepage is `https://termos.ji-eeo.com/`.
- `https://termos.ji-eeo.com/social-preview.png`, the new `og:image`, already answers `200 image/png 220014B`.
- Step 3 done: pushing `8270f36` ran the `Pages` workflow (run 50756989307), which succeeded. On the live site, the
  canonical URL, `og:url`, `og:image`, schema.org `url`, `robots.txt` and `sitemap.xml` all name
  `https://termos.ji-eeo.com/`.
- `http://termos.ji-eeo.com/` now returns `301 Moved Permanently` to `https://termos.ji-eeo.com/`. The 200 in the
  finding was the setting still propagating.
- Not done: Search Console (user).

## Changed 2026-12-28: the page's two demos are YouTube players

At the user's request, the two marketing videos take the place of the two GIFs on the page
([plan](2026-12-28-videos-on-readme-and-site.md)). Each plays in the page, in an upright YouTube player.
`pages.yml` no longer copies `docs/images/demo-short.gif` into the site, so where this plan says "two images"
are copied in, it is now one, `social-preview.png`.
