# Plan: a new demo GIF for `tos chief`, showing its poller find a pull request and an issue

**Status:** done, not committed · **Date:** 2026-12-27 ·
**Builds on:** [prbot moved into termos as `tos chief`](2026-12-27-chief-in-termos.md),
[the issue queue](2026-12-27-issue-queue.md), [the README's demo recording](2026-11-13-finder-demo-gif.md)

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
| 4 | The first tab: `cat ~/tos-issues/todo/*` shows an issue; `iss-widgets-export-button` appears in the tab bar | An issue is a Markdown file in a folder; the poller opens a tab for it |
| 5 | The issue's tab: Claude fixes `report.py` and adds `## Result` to the issue, sped up | Claude solves it in the folder the issue names |
| 6 | `Ctrl+t` `x` closes the tab; the poller's log: "issue done" | Close the tab: the poller moves the issue to done/ and starts the next one |

About 40 seconds shown (**estimate**), at the README demo's size, 832 pixels wide.
**As recorded:** 55 seconds, 832×618 pixels, 0.7 MB (668,424 bytes). Claude is shown at its real speed: with
`CLAUDE_MODEL=sonnet` and `CLAUDE_EFFORT=low` in the demo's settings it took 6 seconds for the review and 10
for the issue, so nothing is sped up. The script still speeds a job up, and says so in the caption, when it
takes more than twice the 6 seconds it allows.

## Options considered

| Question | Chosen | Not chosen, and why |
|---|---|---|
| GitHub | A stand-in web server and `gh` | **A real repository with a real pull request:** needs a repository and a second account to request the review, the recording would depend on GitHub's search delay, and it couldn't be re-run. |
| Claude | The real one | **A stand-in in the published GIF:** the README's other demos show the real Claude Code; a fake screen would be misleading. |
| How the issue appears | The script writes the file; the viewer sees it with `cat` | **Telling a `tos claude` in `~/tos-issues` to write it,** as you do: a third Claude run, about 10 more seconds, for a step that isn't the poller's. The caption says the file can be written by you or by Claude. |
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
- `python3 scripts/demo/chief.py`, twice, with Claude Code 2.1.358: both times Claude found the pull request's
  bug (`discount // 100` is 0 for any discount under 100) and offered to post, and solved the issue (wrote
  `export_csv()`, added a test, ran the tests, added `## Result` to the issue's file). The second recording is
  the one in `docs/images/chief-demo.gif`.
- **Frames looked at, one every 2 seconds:** no name, email address, organisation or repository of yours. What
  shows of the account is Claude Code's start line, "Sonnet 5.6 with low effort · Claude Max". Folders show as
  `/tmp/tosdemo.…/home/…` or `~/…`.
- The poller's log says `issue queue: ~/tos-issues`, with a test for the `~` (`Issues` in `test_chief.py`).
- Python tests, every class but `Zellij`: 51 pass. `cargo test -p tos --test chief`: 3 pass. `cargo fmt --check`:
  clean. `site/index.html`: every tag closed.

**Seen while recording, not changed:** the issue's own file doesn't open in the docs pane when Claude adds
`## Result` to it, because the pane only shows Markdown files inside the folder the agent works in, and the issue
is in `~/tos-issues`. `docs/chief.md` now says so. Opening the issue's file in the pane when the tab starts
would be a change to `tos chief`, and is not part of this plan.
