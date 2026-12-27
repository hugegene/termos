# Plan: a new demo GIF for `tos chief`, showing its poller find a pull request and an issue

**Status:** done, not committed · **Date:** 2026-12-27 ·
**Builds on:** [prbot moved into termos as `tos chief`](2026-12-27-chief-in-termos.md),
[the issue queue](2026-12-27-issue-queue.md), [the README's demo recording](2026-11-13-finder-demo-gif.md)

> **Changed 2026-12-27, later:** the captions are about one and a half times bigger (22-pixel words), at your
> request for the README's animations. This demo's captions are too long for one line at that size, so they
> wrap onto two, and its caption bar is 84 pixels high instead of 40: the GIF is 832×662. The captions' words
> are unchanged. Recorded again for it: 67 seconds shown of 72 recorded, 832×662 pixels, 1.0 MB, with 4 of its
> 14 captions on two lines. `chief.py` now also warns if your login name was on the screen, as `record.py`
> does. Measured in
> [how big the captions can be](../findings/2026-12-27-caption-size.md); decided in
> [the finder demo's plan](2026-11-13-finder-demo-gif.md).

> **Changed 2026-12-27, later still:** the poller's tab is named `tos-chief`, not `poller`
> ([plan](2026-12-27-poller-tab-named-tos-chief.md)). Where this plan says the `poller` tab, the tab bar now
> shows `tos-chief`. Recorded again for it: 65 seconds shown of 70 recorded, 832×662 pixels, 1.0 MB.

> **Changed 2026-12-28:** the README and the site no longer show this GIF. At your request each shows
> [the `tos chief` video](2026-12-27-chief-reel.md) in its place, by its address on YouTube
> ([plan](2026-12-28-videos-on-readme-and-site.md)). `docs/chief.md` still shows the GIF, so the file and
> `scripts/demo/chief.py` stay.

## Decision

- **One GIF, `docs/images/chief-demo.gif`,** replaces the one recorded when `tos chief` was prbot. The README,
  the site and `docs/chief.md` already show that file, so only their words change.
- **It is recorded by a script, `scripts/demo/chief.py`,** the way the README's demos are: `tos` in Ghostty on a
  virtual display, driven by key presses, with captions under the terminal. It uses `recording()` and
  `make_animation()` from `scripts/demo/record.py`.
- **The poller's tab is what the GIF is about.** The viewer sees its log lines appear, and the tabs it opens
  appear in the tab bar, before going to look inside them.
- **GitHub is a stand-in, Claude is real.** The poller talks to a small web server inside the recording script
  (through `TOS_CHIEF_GITHUB_API`, the variable the tests use), which reports one review request when the script
  says so. A stand-in `gh` answers `gh pr view` and `gh pr diff` from a local git repository. Claude Code is the
  real one, with your login, as in the README's demos.
- **`--stand-in` replaces Claude too,** with a script that prints its first message and reports that it has
  finished. It is for working on the tour without spending tokens; the GIF in the repository is made without it.

## What the GIF shows

Everything happens in a home folder of its own under `/tmp`, with a made-up repository `acme/widgets` (a
30-line Python report), cloned at `~/widgets`, and the login `sam`.

```
 ┌──────────────────────────────┐ 2. search: is a review requested?   ┌─────────────────────────────┐
 │ stand-in GitHub: a web server│ ◀───────────────────────────────── │ the poller: tos chief poll, │
 │ inside scripts/demo/chief.py │                                     │ in the tab "poller"         │
 └──────────────────────────────┘                                     └──────────────┬──────────────┘
 ┌──────────────────────────────┐ 4. lists todo/, moves the file                     │
 │ ~/tos-issues                 │ ◀──────────────────────────────────────────────────┤
 └──────────────────────────────┘                                                    │ 3. and 5. new-tab
 ┌──────────────────────────────┐ 1. keys: tos chief start,           ┌──────────────▼──────────────┐
 │ scripts/demo/chief.py        │    Ctrl+t →, cat …, Ctrl+t x        │ tos session in Ghostty, on  │
 │ (xdotool, ffmpeg)            │ ──────────────────────────────────▶ │ a virtual display: the tabs │
 └──────────────────────────────┘ 6. frames, to chief-demo.gif  ◀──── │ rev-2 and iss-…, real Claude│
                                                                      └─────────────────────────────┘
```

| Scene | On screen | Caption |
|---|---|---|
| 1 | `tos chief start` typed; the `poller` tab opens and shows its first log lines | `tos chief start` puts the poller in a tab of its own |
| 2 | The poller's log: "opened tab rev-2"; `rev-2` appears in the tab bar | A review is requested on pull request 2: the poller opens a tab for it |
| 3 | The `rev-2` tab: Claude reviews the diff, sped up; the tab becomes `* rev-2` | Claude reviews it in your clone, then waits for you before posting |
| 4 | The first tab: `cd tos-issues`, `tos claude`, and the task typed to it; Claude writes the issue file, which opens in the docs pane beside it | Start Claude in the issues folder · Tell it the task · Claude writes the task down as an issue |
| 5 | The poller's tab: a new line, "opened tab iss-…"; the tab appears in the tab bar | New line: the poller found the issue, and opened a tab for it in the folder it names |
| 6 | The issue's tab: another Claude fixes `report.py` and adds `## Result` to the issue | Another Claude, in ~/widgets, solves the issue and writes the result into its file |
| 7 | `Ctrl+t` `x` closes the tab; the poller's log: "issue done" | New line: the tab is gone, so the issue moved to done/ and the next one in todo/ can start |

**Every jump from one tab to another has a short caption of its own,** with the keys and the tab's name:
"`Ctrl+t` `3` · the pull request's tab", "`Ctrl+t` `1` · your shell", "`Ctrl+t` `2` · the poller's tab",
"`Ctrl+t` `4` · the issue's tab".

**Changed 2026-12-27, at your request:** scene 4 was `cat ~/tos-issues/todo/*` showing a file the script had
written. Now the issue is made the way you make one, by telling a `tos claude` in `~/tos-issues`; the
recording then goes to the poller's tab to see the new line arrive, and from there to the issue's tab. The
captions at each jump are new too.

About 40 seconds shown (**estimate**), at the README demo's size, 832 pixels wide.
**As recorded** (the version with `tos claude` in `~/tos-issues`): 67 seconds shown of 72 recorded, 832×618
pixels, 0.9 MB. The review took 9 seconds and writing the issue 8, both shown at their real speed; solving the
issue took 11 and is shown at twice the speed, which its caption says. The Claude tabs that the poller opens
use `CLAUDE_MODEL=sonnet` and `CLAUDE_EFFORT=low` from the demo's settings; the `tos claude` typed in
`~/tos-issues` uses the account's default model. The script speeds a job up, and says so in its caption, when
it takes more than about one and a half times the 5 seconds it allows.

## Options considered

| Question | Chosen | Not chosen, and why |
|---|---|---|
| GitHub | A stand-in web server and `gh` | **A real repository with a real pull request:** needs a repository and a second account to request the review, the recording would depend on GitHub's search delay, and it couldn't be re-run. |
| Claude | The real one | **A stand-in in the published GIF:** the README's other demos show the real Claude Code; a fake screen would be misleading. |
| How the issue appears | Telling a `tos claude` in `~/tos-issues` to write it, as you do (your choice, 2026-12-27) | **The script writes the file and the viewer sees it with `cat`** (the first version): 12 seconds shorter, but it doesn't show where issues come from. |
| Keep the old GIF | No | It shows `./bin/start` and `prbot`, commands that no longer exist. |

## Steps

1. `scripts/demo/record.py`: `recording()` takes `prepare`, a function called with the home folder and the
   environment before the terminal starts. It can return the folder the terminal starts in.
2. `scripts/demo/chief.py`: the made-up repository and its pull request branch, the settings file, the stand-in
   `gh` and GitHub, the tour, and the cuts that speed Claude up.
3. `crates/tos/chief/chief.py`: the poller's log names the issue folder with `~` (`~/tos-issues`), as you
   write it in the settings, instead of the full path.
4. Record with `--stand-in` until the tour is right, then with Claude.
5. Look at the frames: nothing of yours (name, email, organisation, repositories) may be in them.
6. `README.md` and `site/index.html`: the words about `tos chief` say what it does now, pull requests and
   issues; the image's description; the image's size on the site.
7. `docs/chief.md`: the note under the image, "recorded when chief was a separate program", goes.
8. `CLAUDE.md`: `scripts/demo/chief.py` in the layout, with how to re-run it.

**Changed 2026-12-27, after the first commit, at your request:** `tos chief` is a feature of its own, not an
example under "Extending". The README has a section "tos chief: Claude tabs for your pull requests and
issues" before "Install", with the GIF; "Extending" keeps one sentence saying `tos chief` is built on the
same commands. The site's section has the same title in place of "Extend it: …". `tos --help` and
`docs/cli.md` describe it the same way.

## Checked (2026-12-27)

- `python3 scripts/demo/chief.py --stand-in`: the tour runs to the end; the frames show each scene.
- `python3 scripts/demo/chief.py`, three times, with Claude Code 2.1.358 (the third after the change to scene 4;
  it is the one in `docs/images/chief-demo.gif` now). In the third, the Claude in `~/tos-issues` found
  `~/widgets` by itself, wrote `todo/2026-12-27-1359-widgets-export-csv-returns-empty.md` with `repo: ~/widgets`,
  and the file opened in the docs pane beside it. The first two: both times Claude found the pull request's
  bug (`discount // 100` is 0 for any discount under 100) and offered to post, and solved the issue (wrote
  `export_csv()`, added a test, ran the tests, added `## Result` to the issue's file).
- **Frames looked at, one every 2 seconds, in each recording:** no name, email address, organisation or repository of yours. What
  shows of the account is Claude Code's start line, "Sonnet 5.6 with low effort · Claude Max", and "Opus 5.6 ·
  Claude Max" in the tab where `tos claude` is typed. Folders show as
  `/tmp/tosdemo.…/home/…` or `~/…`.
- **2026-12-27, later, the recording with the bigger captions** (`python3 scripts/demo/chief.py`, once, Claude
  Code 2.1.358): frames looked at, one every 2 seconds. Claude found the same bug in the pull request and
  waited before posting; the Claude in `~/tos-issues` wrote `todo/2026-12-27-1525-widgets-export-csv-empty.md`;
  the issue's Claude fixed `export_csv()` in 12 seconds, shown at twice the speed. Nothing of yours shows, and
  the script's new warning about your login name did not fire. See
  [the finding](../findings/2026-12-27-docs-pane-copy-recording.md).
- The poller's log says `issue queue: ~/tos-issues`, with a test for the `~` (`Issues` in `test_chief.py`).
- Python tests, every class but `Zellij`: 51 pass. `cargo test -p tos --test chief`: 3 pass. `cargo fmt --check`:
  clean. `site/index.html`: every tag closed.

**Seen while recording, not changed:** the issue's own file doesn't open in the docs pane when Claude adds
`## Result` to it, because the pane only shows Markdown files inside the folder the agent works in, and the issue
is in `~/tos-issues`. `docs/chief.md` now says so. Opening the issue's file in the pane when the tab starts
would be a change to `tos chief`, and is not part of this plan.
