#!/usr/bin/env python3
"""Records the demo of `tos chief`, docs/images/chief-demo.gif: its poller finds a pull request to review and an
issue in its queue, and opens a Claude tab for each.

    cargo build --release
    python3 scripts/demo/chief.py [--tos target/release/tos] [--out FILE.gif|FILE.webp] [--stand-in] [--keep]

The tour: `tos chief start` puts the poller in a tab; a review is requested on pull request 2 and the poller opens
the tab rev-2, where Claude reviews it; a Claude started in ~/tos-issues is told a task and writes it down as an
issue; the poller's tab shows it opening a tab for that issue, where another Claude solves it; closing that tab
moves the issue to done/. A caption names the tab at each jump from one tab to another.

GitHub is a stand-in: a web server in this script, which the poller asks instead of api.github.com
(TOS_CHIEF_GITHUB_API), and a `gh` that answers `gh pr view` and `gh pr diff` from a local repository. Claude
Code is the real one, with your login. `--stand-in` replaces it too, with a script that shows its first message
and says it has finished, and this script then writes the issue itself: for working on the tour without waiting
for Claude.

Needs what record.py needs (Xvfb, Ghostty, xdotool, ffmpeg, LibreOffice, Pillow) and git. Like record.py, nothing
touches your own sessions, settings or files: everything runs with its own HOME under /tmp, removed afterwards.
Plan: docs/plans/2026-12-27-chief-demo-gif.md.

    ┌ Xvfb (virtual display) ─────────────────────────┐  1 key presses    ┌───────────────────────┐
    │ Ghostty ── tos session "main"                   │ ◀─────────────── │ this script           │
    │  tabs: shell · tos-chief · rev-2 · iss-…        │                  │  └ stand-in GitHub    │
    │         └ tos chief poll ───────────────────────┼─ 2 searches ───▶ │    (a web server)     │
    └─────────────────────────────────────────────────┘                  └───────────────────────┘
          │ 3 frames (ffmpeg x11grab)                                          │ 4 captions, and the
          ▼                                                                    ▼   stretches to speed up
       raw.mkv ───────────── 5 ffmpeg: captions, speed, 256 colours ──▶ chief-demo.gif
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import threading
import time
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import record  # noqa: E402
from record import REPO  # noqa: E402

LOGIN = "sam"  # whose reviews are requested
PR_TITLE = "Add a discount to the total"
PR_BODY = "The report's total can now be reduced by a discount, given in percent."
# What the Claude in ~/tos-issues is told. The folder's CLAUDE.md, which the poller wrote, says what to do with it.
TASK = "In widgets, the Export button does nothing: export_csv() in report.py returns an empty string, not CSV"
ISSUE_NAME = "2026-12-27-1530-widgets-export-button.md"  # the issue --stand-in writes; Claude names its own
CLAUDE_SHOWN = 5.0  # seconds that each of Claude's three jobs takes in the animation, at most (sped up to fit)

REPORT = '''"""A sales report: rows of (item, units sold, price)."""

ROWS = [("croissant", 120, 2.50), ("baguette", 80, 3.00), ("eclair", 45, 4.20)]


def total(rows):
    """What the rows sold for."""
    return sum(units * price for _, units, price in rows)


def as_text(rows):
    """The report as a table, with the total on its last line."""
    lines = [f"{item:<10} {units:>5} {price:>6.2f}" for item, units, price in rows]
    return "\\n".join(lines + [f"{'total':<10} {total(rows):>12.2f}"])


def export_csv(rows):
    """What the Export button downloads: the rows as CSV, with a header line."""
    return ""


if __name__ == "__main__":
    print(as_text(ROWS))
'''

# The pull request: a discount, with a bug for the review to find (// rounds every discount under 100 down to 0).
DISCOUNT = [
    ('def total(rows):\n    """What the rows sold for."""\n'
     "    return sum(units * price for _, units, price in rows)\n",
     'def total(rows, discount=0):\n    """What the rows sold for, less `discount` percent."""\n'
     "    return sum(units * price for _, units, price in rows) * (1 - discount // 100)\n"),
    ("def as_text(rows):\n", "def as_text(rows, discount=0):\n"),
    ("{total(rows):>12.2f}", "{total(rows, discount):>12.2f}"),
]

TESTS = '''import unittest

import report


class Report(unittest.TestCase):
    def test_total(self):
        self.assertAlmostEqual(report.total(report.ROWS), 729.0)


if __name__ == "__main__":
    unittest.main()
'''

REPO_GUIDE = '''# widgets

A small Python tool that prints a sales report (`report.py`). Tests: `python3 -m unittest -q`.

- **Reviewing a pull request:** read it with `gh pr view` and `gh pr diff`, without checking its branch out.
  Report at most three findings, the most serious first, in two lines each.
- **Small fixes** need no plan: change the code, run the tests, and say what changed in a few lines.
'''

ISSUE = '''---
repo: ~/widgets
---
# The export button does nothing

`export_csv()` in report.py returns an empty string. It should return
the rows as CSV: a header line, then one line for each row.
'''

SETTINGS = f'''GH_USER={LOGIN}
REPO_DIRS=acme/widgets=~/widgets
ISSUES_DIR=~/tos-issues
POLL_SECS=3
ISSUE_POLL_SECS=1
PERMISSION_MODE=auto
CLAUDE_MODEL=sonnet
CLAUDE_EFFORT=low
'''

# `gh`, as far as the poller and a review need it: the login's token, and pull request 2 read from the clone.
GH = '''#!/usr/bin/env python3
import json
import subprocess
import sys

CLONE = {clone!r}
PR = {pr!r}
a = sys.argv[1:]


def git(*args):
    return subprocess.run(["git", "-C", CLONE, *args], capture_output=True, text=True).stdout


if a[:2] == ["auth", "token"]:
    print("stand-in-token")
elif a[:2] == ["auth", "status"]:
    print("github.com\\n  ✓ Logged in to github.com account {login}")
elif a[:2] == ["pr", "view"]:
    if "--json" in a:
        files = [dict(path=p, additions=3, deletions=3) for p in git("diff", "--name-only", "main...discount").split()]
        full = dict(PR, files=files, comments=[], reviews=[], latestReviews=[], reviewRequests=[dict(login={login!r})],
                    commits=[dict(oid=git("rev-parse", "discount").strip(), messageHeadline=PR["title"])],
                    additions=3, deletions=3, changedFiles=len(files), mergeable="MERGEABLE", labels=[],
                    statusCheckRollup=[dict(name="tests", status="COMPLETED", conclusion="SUCCESS")])
        print(json.dumps({{f: full.get(f) for f in a[a.index("--json") + 1].split(",")}}))
    else:
        print(f"{{PR['title']}} acme/widgets#2\\nOpen • alex wants to merge 1 commit into main from discount\\n"
              f"Reviewers: {login} (Requested)\\n\\n  {{PR['body']}}\\n\\nView this pull request on GitHub: {{PR['url']}}")
elif a[:2] == ["pr", "diff"]:
    print(git("diff", *(["--name-only"] if "--name-only" in a else []), "main...discount"), end="")
elif a[:2] == ["pr", "checks"]:
    print("tests\\tpass\\t12s\\thttps://github.com/acme/widgets/actions")
elif a[:2] == ["pr", "list"]:
    print("2\\t" + PR["title"] + "\\tdiscount\\tOPEN")
elif a[:2] == ["repo", "view"]:
    print("acme/widgets")
elif a[:1] == ["api"]:
    print("[]")
elif a[:2] in (["pr", "review"], ["pr", "comment"], ["pr", "merge"], ["pr", "close"]):
    sys.exit("stand-in gh: this is a recording, nothing is posted")
'''

# Claude's stand-in (--stand-in): shows where it started and its first message, then says it has finished, as
# Claude Code's Stop hook does, and waits to be closed.
STAND_IN = '''#!/bin/sh
for a; do last=$a; done
printf '\\n  (a stand-in for Claude Code, started in %s)\\n\\n  > %s\\n\\n' "$PWD" "$last"
sleep 4
echo '{}' | tos chief hook stop
printf '  Finished. Waiting for you.\\n'
exec sleep 3600
'''


class GitHub(BaseHTTPRequestHandler):
    """GitHub's API, as far as the poller asks it: no pull request needs you, until `requested` is set; then your
    review is requested on acme/widgets#2."""

    requested = threading.Event()
    head = ""  # the pull request's commit

    def answer(self, body):
        data = json.dumps(body).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def pull_request(self):
        url = "https://github.com/acme/widgets/pull/2"
        return {"id": 1002, "number": 2, "title": PR_TITLE, "body": PR_BODY, "state": "open", "html_url": url,
                "repository_url": f"http://{self.headers['Host']}/repos/acme/widgets",
                "user": {"login": "alex", "type": "User"}, "created_at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
                "head": {"sha": self.head, "ref": "discount"}, "base": {"ref": "main"}}

    def do_GET(self):
        path, _, query = self.path.partition("?")
        if path == "/search/issues":
            wanted = self.requested.is_set() and "review-requested" in query
            self.answer({"items": [self.pull_request()] if wanted else []})
        elif path == "/repos/acme/widgets/pulls/2":
            self.answer(self.pull_request())
        elif path == "/user":
            self.answer({"login": LOGIN})
        else:  # reviews, comments, the timeline: none yet
            self.answer([])

    def do_POST(self):  # GraphQL, for `tos chief threads 2`: no reviews or comments yet
        self.rfile.read(int(self.headers.get("Content-Length") or 0))
        none = {"nodes": []}
        self.answer({"data": {"repository": {"pullRequest": {
            "title": PR_TITLE, "url": "https://github.com/acme/widgets/pull/2", "author": {"login": "alex"},
            "headRefName": "discount", "headRefOid": self.head, "reviews": none, "comments": none, "reviewThreads": none}}}})

    def log_message(self, *args):
        pass


def executable(path, text):
    path.write_text(text)
    path.chmod(0o755)


def make_world(home, env, github, stand_in):
    """The home folder the demo runs in: a clone of acme/widgets with pull request 2 on a branch, chief's settings,
    and the stand-ins on PATH. Returns the folder the terminal starts in."""
    clone = home / "widgets"
    clone.mkdir()
    git_env = {**env, "GIT_AUTHOR_NAME": "Alex", "GIT_AUTHOR_EMAIL": "alex@example.com",
               "GIT_COMMITTER_NAME": "Alex", "GIT_COMMITTER_EMAIL": "alex@example.com", "GIT_CONFIG_GLOBAL": "/dev/null"}

    def git(*args):
        return subprocess.run(["git", "-C", str(clone), *args], env=git_env, check=True, capture_output=True,
                              text=True).stdout.strip()

    git("init", "-q", "-b", "main")
    (clone / "report.py").write_text(REPORT)
    (clone / "test_report.py").write_text(TESTS)
    (clone / "CLAUDE.md").write_text(REPO_GUIDE)
    git("add", "-A")
    git("commit", "-q", "-m", "A sales report")
    git("checkout", "-q", "-b", "discount")
    changed = REPORT
    for old, new in DISCOUNT:
        assert changed.count(old) == 1, old
        changed = changed.replace(old, new)
    (clone / "report.py").write_text(changed)
    git("commit", "-q", "-am", PR_TITLE)
    GitHub.head = git("rev-parse", "HEAD")
    git("checkout", "-q", "main")
    # A remote that is a folder, so nothing Claude tries (git fetch, git pull) leaves this machine.
    remote = home / "widgets.git"
    subprocess.run(["git", "init", "-q", "--bare", str(remote)], env=git_env, check=True)
    git("remote", "add", "origin", str(remote))
    git("push", "-q", "origin", "main", "discount", "discount:refs/pull/2/head")
    # Claude's commits, if it makes any, need a name.
    git("config", "user.name", "Sam")
    git("config", "user.email", "sam@example.com")

    bin_dir = home / "bin"
    bin_dir.mkdir()
    pr = {"number": 2, "title": PR_TITLE, "body": PR_BODY, "state": "OPEN", "isDraft": False,
          "url": "https://github.com/acme/widgets/pull/2", "author": {"login": "alex"},
          "headRefName": "discount", "baseRefName": "main", "headRefOid": GitHub.head}
    executable(bin_dir / "gh", GH.format(clone=str(clone), pr=pr, login=LOGIN))
    executable(bin_dir / "notify-send", "#!/bin/sh\nexit 0\n")  # the display has nothing that shows notifications
    if stand_in:
        executable(bin_dir / "claude", STAND_IN)
    settings = home / ".config/termos/chief.env"
    settings.parent.mkdir(parents=True)
    settings.write_text(SETTINGS)
    (home / ".bashrc").write_text('PS1="\\[\\e[1;32m\\]\\w\\[\\e[0m\\] $ "\n')

    env["PATH"] = f"{bin_dir}:{env['PATH']}"
    env["TOS_CHIEF_GITHUB_API"] = github
    if not stand_in:  # the clone trusted, as the sample folder is: no "do you trust this folder?" in the tabs
        seen = Path(env["CLAUDE_CONFIG_DIR"]) / ".claude.json"
        cfg = json.loads(seen.read_text())
        for folder in (clone, home / "tos-issues", home):
            cfg["projects"][str(folder)] = {"hasTrustDialogAccepted": True}
        seen.write_text(json.dumps(cfg))
    return home


def tabs(d):
    """The session's tabs, as `tos action list-tabs -j` gives them."""
    out = subprocess.run([str(d.tos), "action", "list-tabs", "-j"], env=d.env, capture_output=True, text=True).stdout
    try:
        return json.loads(out)
    except ValueError:
        return []


def tab_named(d, name):
    """The tab `name`, with or without the "* " of a finished first pass. None if there's none."""
    return next((t for t in tabs(d) if t["name"] in (name, "* " + name)), None)


def wait_until(cond, what, timeout):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        if cond():
            return
        time.sleep(0.2)
    raise RuntimeError(f"timed out after {timeout:.0f} s waiting for {what}")


def go_to(d, tab):
    """`Ctrl+t` and the tab's number on the tab bar. `tab` is that number, or the tab's name."""
    if not isinstance(tab, int):
        names = [t["name"] for t in tabs(d)]
        tab = next(i for i, n in enumerate(names, 1) if n in (tab, "* " + tab))
    d.key("ctrl+t", gap=0.3, wait=0)
    d.key(str(tab), wait=0.8)


def claude_works(d, done, what, caption, shown=CLAUDE_SHOWN, timeout=420):
    """Shows `caption` and waits until `done()`: Claude has finished `what`. If that takes longer than `shown`
    seconds, the stretch is sped up to fit, and the caption says by how much."""
    start = d.now()
    d.captions.append((start, caption))
    at = len(d.captions) - 1
    looked = [start]

    def finished():
        # A look at the screen about once a second: reading it is how record.py notices your login name on it.
        if d.now() - looked[0] >= 1.0:
            looked[0] = d.now()
            d.screen()
        return done()

    wait_until(finished, f"Claude to finish {what}", timeout)
    time.sleep(1.0)  # its last lines are drawn
    factor = round((d.now() - start) / shown)
    if factor >= 2:
        d.captions[at] = (start, f"{caption} (sped up {factor}×)")
        d.fast.append((start, d.now(), factor))


def first_pass_done(d, tab):
    """Whether Claude in `tab` has finished its first pass: chief's Stop hook then puts "* " before the tab's name."""
    return lambda: any(t["name"] == "* " + tab for t in tabs(d))


def jump(d, tab, what, pause=0.7):
    """Goes to `tab` (its name, or its number), under a caption that shows the keys and says which tab it is."""
    if not isinstance(tab, int):
        names = [t["name"] for t in tabs(d)]
        tab = next(i for i, n in enumerate(names, 1) if n in (tab, "* " + tab))
    d.caption(f"`Ctrl+t` `{tab}` · {what}", pause=pause)
    go_to(d, tab)


def tour(d, issues, stand_in):
    d.caption("In a tos session", pause=0.5)
    d.type("tos attach")
    d.key("Return", wait=1.3)

    # 1. The poller.
    d.caption("`tos chief start` puts its poller in a tab of its own", pause=0.4)
    d.type("tos chief start")
    d.key("Return", wait=0)
    wait_until(lambda: tab_named(d, "tos-chief"), "the poller's tab", 20)
    if not (tab_named(d, "tos-chief") or {}).get("active"):
        go_to(d, "tos-chief")
    d.snap()
    time.sleep(1.6)
    d.caption("The poller asks GitHub which pull requests need you (every minute; here, every 3 seconds)", pause=2.6)

    # 2. A review is requested: the poller's next search finds it.
    GitHub.requested.set()
    wait_until(lambda: tab_named(d, "rev-2"), "the tab rev-2", 30)
    d.caption("New line: your review is requested on pull request 2, and the poller opened the tab rev-2", pause=2.4)
    d.snap()

    # 3. Inside it. Claude is at work by now.
    jump(d, "rev-2", "the pull request's tab")
    claude_works(d, first_pass_done(d, "rev-2"), "the review", "Claude, in your clone, reviews the pull request")
    d.caption("`* rev-2`: the review is ready, and nothing is posted until you say so", pause=1.0)
    d.snap()
    time.sleep(2.6)

    # 4. An issue, made the way you make one: tell a Claude that runs in the issues folder.
    jump(d, 1, "your shell")
    d.caption("Start Claude in the issues folder", pause=0.3)
    d.type("cd tos-issues")
    d.key("Return", wait=0.3)
    d.type("tos claude")
    d.key("Return", wait=0.5)
    if stand_in:
        time.sleep(1.5)
    else:
        d.wait_screen(lambda s: "❯" in s, "Claude's prompt", timeout=40)
        time.sleep(1.0)
    d.caption("Tell it the task", pause=0.3)
    d.xdo("type", "--delay", "30", TASK)
    time.sleep(0.5)
    d.key("Return", wait=0)
    if stand_in:
        (issues / "todo" / ISSUE_NAME).write_text(ISSUE)
    written = lambda: sorted((issues / "todo").glob("*.md"))
    claude_works(d, written, "the issue", "Claude writes the task down as an issue: a Markdown file in todo/")
    # The poller takes a file 3 seconds after it was last changed. A time a little ahead gives the recording those
    # seconds to show the file, and then to be in the poller's tab when its line comes.
    ahead = time.time() + 2.5
    for issue in written():
        os.utime(issue, (ahead, ahead))
    d.caption("The issue, beside Claude: the task, and the folder to work in", pause=1.0)
    d.snap()
    time.sleep(1.4)

    # 5. The poller finds it.
    jump(d, "tos-chief", "the poller's tab", pause=0.5)
    wait_until(lambda: any(t["name"].startswith("iss-") for t in tabs(d)), "the issue's tab", 40)
    issue_tab = next(t["name"] for t in tabs(d) if t["name"].startswith("iss-"))
    d.caption("New line: the poller found the issue, and opened a tab for it in the folder it names", pause=2.6)
    d.snap()

    # 6. Inside it.
    jump(d, issue_tab, "the issue's tab")
    claude_works(d, first_pass_done(d, issue_tab), "the issue",
                 "Another Claude, in ~/widgets, solves the issue and writes the result into its file")
    d.caption("Solved. The next issue for this folder waits until you close this tab", pause=1.0)
    d.snap()
    time.sleep(2.6)

    # 7. Closing the tab is what says "done".
    d.caption("`Ctrl+t` `x` closes the tab", pause=0.6)
    d.key("ctrl+t", gap=0.3, wait=0)
    d.key("x", wait=0.6)
    wait_until(lambda: not tab_named(d, issue_tab), "the issue's tab to close", 10)
    wait_until(lambda: sorted((issues / "done").glob("*.md")), "the issue to reach done/", 15)
    if not (tab_named(d, "tos-chief") or {}).get("active"):
        jump(d, "tos-chief", "the poller's tab", pause=0.5)
    d.caption("New line: the tab is gone, so the issue moved to done/ and the next one in todo/ can start", pause=1.0)
    d.snap()  # before the end: the palette's frame must be one that was recorded
    time.sleep(3.6)
    # What Claude left, for whoever runs this to check.
    for done in sorted((issues / "done").glob("*.md")):
        print(f"--- {done.name}, in done/\n{done.read_text()}")


@contextmanager
def recorded(tos, stand_in, tour=tour, **how):
    """Records a tour, with the stand-in GitHub running, and gives the Demo once the recording has stopped: make
    what you need from demo.raw before leaving the `with`. `tour` is this script's, or chief_reel.py's own, called
    the same way. `how` goes to record.recording (the terminal's size, `keep`)."""
    server = ThreadingHTTPServer(("127.0.0.1", 0), GitHub)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    github = f"http://127.0.0.1:{server.server_address[1]}"
    homes = []

    def prepare(home, env):
        homes.append(home)
        return make_world(home, env, github, stand_in)

    try:
        with record.recording(tos, use_claude=not stand_in, prepare=prepare, **how) as demo:
            try:
                tour(demo, homes[0] / "tos-issues", stand_in)
            except Exception:
                print("--- the screen when it failed\n" + demo.screen(), file=sys.stderr)
                log = Path(demo.env["TOS_STATE_DIR"]) / "chief/chief.log"
                if log.exists():
                    print("--- the poller's log\n" + log.read_text(), file=sys.stderr)
                raise
            finally:
                demo.stop()
            yield demo
    finally:
        server.shutdown()


def needs(stand_in):
    """Stops if a program the recording needs is missing."""
    for prog in ["Xvfb", "xdotool", "ffmpeg", "soffice", "ghostty", "dbus-run-session", "git", "python3"] + (
            [] if stand_in else ["claude"]):
        if not shutil.which(prog):
            sys.exit(f"{prog} is needed")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--tos", default=str(REPO / "target/release/tos"))
    ap.add_argument("--out", action="append", help="the animation to write, .gif or .webp; give it again for more "
                                                   "(default: docs/images/chief-demo.gif)")
    ap.add_argument("--stand-in", action="store_true", help="a stand-in for Claude Code too, to try the tour")
    ap.add_argument("--keep", action="store_true", help="keep the work folder (raw video, captions, logs)")
    args = ap.parse_args()
    outs = [Path(o) for o in args.out or [REPO / "docs/images/chief-demo.gif"]]
    for out in outs:
        if out.suffix not in (".webp", ".gif"):
            sys.exit(f"{out}: the name must end in .webp or .gif")
    tos = Path(args.tos).resolve()
    if not tos.is_file():
        sys.exit(f"{tos} not found; run cargo build --release first")
    needs(args.stand_in)

    with recorded(tos, args.stand_in, keep=args.keep) as demo:
        length, size = demo.length, demo.size
        for out in outs:
            out.parent.mkdir(parents=True, exist_ok=True)
            cuts = record.full_cuts(demo.fast, length)
            bar = record.make_animation(demo.raw, demo.captions, cuts, demo.snaps, length, size, out, demo.work)
            shown = sum((min(b, length) - a) / f for a, b, f in cuts)
            print(f"{out}: {out.stat().st_size / 1e6:.1f} MB, {shown:.0f} s ({length:.0f} s recorded), "
                  f"{size[0]}x{size[1] + bar}")
        for a, b, f in demo.fast:
            print(f"  sped up {f}x: {a:.1f}-{b:.1f} s")
        record.warn_if_private(demo)


if __name__ == "__main__":
    main()
