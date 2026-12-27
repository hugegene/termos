#!/usr/bin/env python3
"""Makes the marketing video of `tos chief` for Facebook Reels and YouTube Shorts: 1080×1920, with a voice-over.

    cargo build --release
    python3 scripts/demo/chief_reel.py [--out dist/termos-chief-reel.mp4] [--take DIR] [--stand-in]
                                       [--voices DIR] [--voice NAME] [--tos target/release/tos]

The story, issues first: `tos chief start` puts the poller in a tab, and its log names the issue queue's folder;
a Claude started in that folder is told two tasks and writes each down as an issue; the poller opens a tab for
the first, where another Claude solves it; closing that tab starts the second; then a review is requested on a
pull request, and the poller opens a tab where Claude reviews it and waits.

It runs in the made-up world of chief.py, which records docs/images/chief-demo.gif (see there: GitHub is a
stand-in, Claude Code is the real one), with a tour of its own, and films it the way reel.py films its tour: in
a terminal of 80×26 cells with large text, through a camera that shows the part of the screen where things
happen, each scene as long as its sentence of the voice-over. --take DIR keeps the recording, and the video is
made again from it without recording; --stand-in replaces Claude Code too, to try the camera and the words
without waiting for Claude. Plan: docs/plans/2026-12-27-chief-reel.md.

    ┌ chief.py ───────────────┐ 1 the world, and the     ┌ this script ──────────────┐
    │ the made-up repository, │   recording's set-up     │ tour(): the keys, and the │
    │ the stand-in GitHub,    │ ───────────────────────▶ │ moments it names          │
    │ what a tour is made of  │   (recorded(tour=…))     │ story(): the scenes, each │
    └─────────────────────────┘                          │ a sentence, a caption and │
                                                         │ the camera's shots        │
                                                         └────────────┬──────────────┘
                                                                      │ 2 raw.mkv, take.json, the scenes
    ┌ reel.py ────────────────────────────────────────────────────────▼──────────────┐
    │ Kokoro reads the sentences; Chrome draws the captions and the end card from    │
    │ reel.html; the camera's view of each frame goes to ffmpeg: termos-chief-reel.mp4│
    └────────────────────────────────────────────────────────────────────────────────┘
"""

import os
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import chief  # noqa: E402
import reel  # noqa: E402
from reel import Scene, Shot  # noqa: E402


LEFT = 56  # columns in the camera's closer view: the first tabs of the tab bar and the start of each line
# What the Claude in ~/tos-issues is told: two tasks for one repository, so that the second issue waits until
# the first one's tab is closed. The folder's CLAUDE.md, which the poller wrote, says to write a file for each.
TASKS = ("Two tasks for widgets. 1: the Export button does nothing, export_csv() in report.py returns an empty "
         "string, not CSV. 2: the report has no header line above its rows")
# The second issue --stand-in writes (the first is chief.py's). Claude names and words its own.
ISSUE2_NAME = "2026-12-27-1531-widgets-report-header.md"
ISSUE2 = '''---
repo: ~/widgets
---
# The report has no header line

`as_text()` in report.py prints the rows without saying what each column is.
It should start with a header line: item, units, price.
'''


def issue_tab(d):
    """Waits until the poller has opened an issue's tab, and gives the tab's name."""
    chief.wait_until(lambda: any(t["name"].startswith("iss-") for t in chief.tabs(d)), "an issue's tab", 40)
    return next(t["name"] for t in chief.tabs(d) if t["name"].startswith("iss-"))


def close_tab(d, name):
    """`Ctrl+t` `x` closes the tab in front, `name`. Leaves the poller's tab in front."""
    d.key("ctrl+t", gap=0.3, wait=0)
    d.key("x", wait=0.6)
    chief.wait_until(lambda: not chief.tab_named(d, name), f"the tab {name} to close", 10)


def to_poller(d):
    if not (chief.tab_named(d, "tos-chief") or {}).get("active"):
        chief.go_to(d, "tos-chief")


def tour(d, issues, stand_in):
    """The video's story, issues first. It names its moments (d.mark) and notes where the panes are (d.look),
    which story() cuts its scenes between. A moment named "to_…" is just before the keys that go there."""
    todo, done = issues / "todo", issues / "done"
    d.type("tos attach")
    d.key("Return", wait=1.3)

    # 1. The poller, in a tab of its own. Its first lines name the issue queue's folder.
    d.mark("start")
    d.type("tos chief start")
    d.key("Return", wait=0)
    chief.wait_until(lambda: chief.tab_named(d, "tos-chief"), "the poller's tab", 20)
    to_poller(d)
    d.mark("poller")
    time.sleep(3.2)

    # 2. Two issues, made the way you make them: tell a Claude that runs in the issue queue's folder.
    d.mark("to_shell")
    chief.go_to(d, 1)
    d.mark("shell")
    d.type("cd tos-issues")
    d.key("Return", wait=0.3)
    d.type("tos claude")
    d.key("Return", wait=0.5)
    if stand_in:
        time.sleep(1.5)
    else:
        d.wait_screen(lambda s: "❯" in s, "Claude's prompt", timeout=40)
        time.sleep(1.0)
    d.mark("task")
    d.xdo("type", "--delay", "30", TASKS)
    time.sleep(0.5)
    d.mark("told")
    d.key("Return", wait=0)
    if stand_in:
        (todo / chief.ISSUE_NAME).write_text(chief.ISSUE)
        (todo / ISSUE2_NAME).write_text(ISSUE2)

    def hold_back(seconds):
        """The poller takes a file 3 seconds after it was last changed: a time `seconds` ahead keeps it waiting
        that much longer. Returns the files waiting."""
        files = sorted(todo.glob("*.md"))
        ahead = time.time() + seconds
        for issue in files:
            os.utime(issue, (ahead, ahead))
        return files

    # Until both are written, the first is held back, so that it isn't taken while Claude writes the second.
    chief.claude_works(d, lambda: len(hold_back(3.0)) >= 2, "the two issues", "Claude writes the issues")
    # Then both are, for as long as the recording needs to show an issue and to reach the poller's tab.
    hold_back(2.5)
    d.mark("issue")
    d.look("issue")  # Claude's pane, and the docs pane with an issue
    time.sleep(2.6)

    # 3. The poller takes the first one, and opens a tab for it in the folder it names.
    d.mark("to_poller")
    chief.go_to(d, "tos-chief")
    d.mark("at_poller")
    first = issue_tab(d)
    d.mark("issue_tab")
    time.sleep(2.6)
    d.mark("to_solving")
    chief.go_to(d, first)
    d.mark("solving")
    chief.claude_works(d, chief.first_pass_done(d, first), "the first issue", "Claude solves the first issue")
    d.mark("solved")
    time.sleep(3.0)

    # 4. Closing the tab is what says "done": the second issue, for the same folder, starts.
    d.mark("to_close")
    close_tab(d, first)
    chief.wait_until(lambda: len(list(done.glob("*.md"))) >= 1, "the first issue to reach done/", 15)
    to_poller(d)
    d.mark("closed")
    second = issue_tab(d)
    d.mark("next_tab")
    time.sleep(2.2)
    d.mark("to_next")
    chief.go_to(d, second)
    d.mark("next")
    chief.claude_works(d, chief.first_pass_done(d, second), "the second issue", "Claude solves the second issue")
    d.mark("next_solved")
    time.sleep(1.0)
    # Not in the video: its tab closed too. With an issue's tab open, the pull request's tab would be cut off at
    # the right edge of a terminal this narrow.
    close_tab(d, second)
    chief.wait_until(lambda: len(list(done.glob("*.md"))) >= 2, "the second issue to reach done/", 15)
    to_poller(d)
    time.sleep(1.5)

    # 5. A review is requested: the poller's next search of GitHub finds it, and Claude reviews in a tab.
    d.mark("requested")
    chief.GitHub.requested.set()
    chief.wait_until(lambda: chief.tab_named(d, "rev-2"), "the tab rev-2", 30)
    d.mark("review_tab")
    time.sleep(2.4)
    d.mark("to_review")
    chief.go_to(d, "rev-2")
    d.mark("reviewing")
    chief.claude_works(d, chief.first_pass_done(d, "rev-2"), "the review", "Claude reviews the pull request")
    d.mark("reviewed")
    time.sleep(3.6)
    d.mark("end")
    # What Claude left, for whoever runs this to check.
    for file in sorted(done.glob("*.md")):
        print(f"--- {file.name}, in done/\n{file.read_text()}")


def story(take):
    """The video's scenes, cut between the moments tour() names."""
    whole = (0, 0, take["cols"], take["rows"])
    left = (0, 0, LEFT, take["rows"])
    # Where the docs pane opened beside the Claude that wrote the issues (with --stand-in there is none).
    docs = reel.pane_views(take, "issue").get("docs", whole)
    return [
        # A later moment, first: three tabs, and the first issue solved.
        Scene("Meet tos chief. It hands your tasks and your pull requests to Claude Code, each in a tab of its own.",
              "Meet *tos chief*: Claude tabs for your issues and pull requests",
              [Shot("solved+0.4", "to_close", whole, left, move=(0.45, 0.9))]),
        Scene("Start it with one command. Its poller watches one folder for issues.",
              "`tos chief start`: its poller watches *one folder* for issues",
              [Shot("start-0.2", "poller-0.1", left, share=1.9),
               Shot("poller", "to_shell", left, share=2.82)]),
        Scene("Issues for all your repositories go in that folder. Tell Claude your tasks, and it writes them down.",
              "Issues for *all your repositories* go in that folder",
              # The docs pane opens when the first file is written. The scene stays on it a second longer than
              # the sentence: it is where the viewer sees what an issue is, and the folder it names.
              [Shot("shell", "task-0.3", left, share=2.6),
               Shot("task", "told+0.3", left, whole, share=1.7, move=(0.0, 0.4)),
               Shot("told+0.3", "issue-0.5", whole, share=0.6),
               Shot("issue-0.5", "issue+2.4", whole, docs, share=2.4, move=(0.0, 0.45))], hold=1.0),
        Scene("The poller picks one up, and opens a Claude tab to solve it.",
              "The poller picks one up: Claude *solves it* in its own tab",
              [Shot("issue_tab-1.6", "issue_tab+0.9", whole, share=1.8),
               Shot("solving", "solved+0.4", left, share=2.78)], hold=0.6),
        Scene("Close the tab, and the next issue starts by itself.",
              "Close the tab: the *next issue* starts",
              # The tab closes, the poller's log says so and opens the next one; then inside it, Claude starting.
              [Shot("to_close-0.4", "next_tab+1.3", whole, share=3.0),
               Shot("next+0.3", "next+2.3", left, share=2.04)], hold=1.4),
        Scene("It watches GitHub too. When your review is requested, Claude reviews the pull request in your clone.",
              "It watches GitHub too: Claude *reviews* the pull request",
              # The tab appears as the voice says "when your review is requested".
              [Shot("review_tab-2.0", "review_tab+1.2", left, share=3.4),
               Shot("to_review+0.5", "reviewed", left, share=3.1)]),
        Scene("The review waits for you. Nothing is posted until you say so.",
              "Nothing is posted *until you say so*",
              [Shot("reviewed", "end", left, whole, move=(0.1, 0.6))]),
        Scene("tos chief comes with termos. Free and open source, for Linux and Mac. Find the links in the caption.",
              "", [], cards=((0.0, "endchief"),), hold=reel.END_HOLD),
    ]


def record_take(args, take):
    """Records the tour into `take`: raw.mkv and take.json."""
    tos = Path(args.tos).resolve()
    if not tos.is_file():
        sys.exit(f"{tos} not found; run cargo build --release first")
    chief.needs(args.stand_in)
    with chief.recorded(tos, args.stand_in, tour=tour, cols=reel.COLS, rows=reel.ROWS, font_size=reel.FONT_SIZE,
                        fps=reel.FPS, screen=reel.SCREEN) as demo:
        reel.save_take(demo, take)


def main():
    ap = reel.arguments(__doc__.split("\n")[0], "termos-chief-reel.mp4")
    ap.add_argument("--stand-in", action="store_true", help="a stand-in for Claude Code too, to try the video")
    reel.run(ap.parse_args(), record_take, story)


if __name__ == "__main__":
    main()
