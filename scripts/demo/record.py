#!/usr/bin/env python3
"""Records the demo for the README, an animated WebP: tos in Ghostty on a virtual display, driven by key presses.

    cargo build --release
    python3 scripts/demo/record.py [--tos target/release/tos] [--out FILE.webp|FILE.gif ...] [--no-claude]
                                   [--terminal ghostty|xterm] [--video FILE] [--image FILE]

By default it writes docs/images/finder-demo.webp (lossless) and docs/images/finder-demo.gif (256 colours, so the
pictures band a little), from one recording. --video and --image show your own video and picture instead of the
made-up ones (see make_files.py); the README's demo uses a video and a frame from ~/ghibli-video.

The tour: `tos attach` from a plain shell and a finder tab; a new tab where `tos claude` writes a plan into a
folder, plans/, and it opens in the docs pane beside it; in the docs pane, `/` finds a word of the plan, `v` `j`
`y` copy the lines of that step, and they are pasted into Claude's prompt; back in the finder, into the folder,
where the plan is previewed, and out again; then a walk through every kind of file. Nothing is edited: the
finder only shows files. `--no-claude` leaves Claude out, with the find, the copy and the paste, and writes the
plan itself.

The short animation (--short-out, about 35 s) shows tos as a companion for Claude Code: all of the above up to
the way out of the folder, then the web page as formatted text, the spreadsheet, a PDF page and the picture. It
leaves out the video, the Word file, README.md and the CSV grid, which only the full tour shows.

Captions are drawn under the terminal, in a bar one line high; if a caption of an animation is too wide for
one line, it wraps, and that animation's bar is two lines high.

Claude can put your login name on the screen while it works, by listing files with their owner, say. The script
reads the screen as it goes: such stretches of Claude's work are left out of the animations, and it warns if
the name showed anywhere else.

The short animation (--short-out, about 40 s) shows tos as a companion for Claude Code: all of the above up to
the paste, then the web page as formatted text, the spreadsheet, a PDF page and the picture. It leaves out the
video, the Word file, README.md and the CSV grid, which only the full tour shows.

Needs Xvfb, Ghostty (or xterm with sixel, as Ubuntu's is), xdotool, ffmpeg, LibreOffice and Python with Pillow,
openpyxl and matplotlib; for the Claude part, Claude Code signed in. Nothing touches your own sessions or files:
tos and Claude run with their own HOME, sockets, state and Claude config in a folder under /tmp, and Ghostty with
its own D-Bus; all of it is ended and removed afterwards. Plan: docs/plans/2026-11-13-finder-demo-gif.md.

    ┌ Xvfb :N (virtual display) ───────────────────┐
    │  Ghostty (kitty images), own D-Bus           │  1 key presses   ┌──────────┐
    │   └ bash ── tos attach ── tos server ◀───────┼──────────────────│ this     │
    │   tabs: finder · claude + docs pane          │  (xdotool)       │ script   │
    └──────────────────────────────────────────────┘                  └──────────┘
          │ 2 frames (ffmpeg x11grab)                                       │ 3 captions and fast-forwards,
          ▼                                                                 ▼   with their times
       raw.mkv ──────────── 4 ffmpeg: captions, speed, lossless WebP ──▶ finder-demo.webp
"""

import argparse
import json
import os
import pwd
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from contextlib import contextmanager
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent

COLS, ROWS = 104, 34  # 8×17-pixel cells: 832×578, about the width GitHub shows a README image at
FPS = 15
CAPTION_H = 52  # the bar under the terminal, for captions of one line
CAPTION_H2 = 84  # and where a caption of the animation needs two
CAPTION_MARGIN = 14  # left and right of a caption
CAPTION_SIZES = (22, 20)  # pixels: the words, and the keys in their boxes
KEY_PAD, KEY_GAP = 18, 5  # a key's box is this much wider than its text, and this far from what follows
# What Claude is asked for, here and in reel.py: the plan in a folder, which the finder then walks into.
PLAN = "plans/online-orders.md"
PLAN_PROMPT = f"Write a short plan in {PLAN} for taking the bakery's orders online: a title and 5 numbered steps"
# The plan --no-claude writes, to try the finder's part without Claude Code.
PLAN_STAND_IN = """\
# Plan: Taking the Bakery's Orders Online

1. **Decide what can be ordered.** List the breads and cakes, their prices, and how much notice each one needs.
2. **Choose where orders are taken.** Compare a hosted shop with an add-on for the till, by monthly cost and fees.
3. **Build the menu and the checkout.** Add photos, pickup times and card payments, and try it on a phone.
4. **Set up the bakery's side.** Decide who sees new orders, who confirms them, and how they are labelled.
5. **Test, then launch.** Take trial orders from friends, fix what breaks, and tell customers in the shop.
"""
CLAUDE_SHOWN = 6.0  # seconds that Claude's work takes in the full animation, at most (it's sped up to fit)
CLAUDE_SHOWN_SHORT = 2.0  # and in the short one

# Catppuccin Mocha: background, foreground and the 16 ANSI colours.
BG, FG = "#1e1e2e", "#cdd6f4"
ANSI = ["#45475a", "#f38ba8", "#a6e3a1", "#f9e2af", "#89b4fa", "#f5c2e7", "#94e2d5", "#bac2de",
        "#585b70", "#f38ba8", "#a6e3a1", "#f9e2af", "#89b4fa", "#f5c2e7", "#94e2d5", "#a6adc8"]

# Keys of ~/.claude.json that say who you are or what you work on; the rest (notices and tips already seen) is
# copied so Claude starts without first-run notices.
CLAUDE_PRIVATE = {"oauthAccount", "userID", "machineID", "projects", "githubRepoPaths", "skillUsage", "pluginUsage",
                  "agentLastUsed", "feedbackSurveyState", "feedbackDraftsTurnOffPromptDeclines",
                  "replBridgePlaceholders"}


def private_words():
    """What a public recording must not show of you: your login name, and the full name your account has.
    Claude can put them on the screen, for example by listing files with their owner (`ls -l`)."""
    me = pwd.getpwuid(os.getuid())
    return sorted(w for w in {me.pw_name, me.pw_gecos.split(",")[0].strip()} if len(w) >= 3)


PRIVATE = private_words()


def shows_private(screen):
    """Whether `screen` has one of PRIVATE as a word of its own."""
    return any(re.search(rf"(?<![A-Za-z0-9]){re.escape(w)}(?![A-Za-z0-9])", screen) for w in PRIVATE)


class Demo:
    def __init__(self, env, t0, tos):
        self.env = env
        self.t0 = t0
        self.tos = tos
        self.captions = []  # (start, text)
        self.fast = []  # (start, end, factor): stretches shown sped up
        self.snaps = []  # (time, weight): frames the GIF's palette is made from
        self.short = []  # (start, end, factor): the stretches the short animation is cut from, in order
        self.factors = {"full": 1, "short": 1}  # how much Claude's work is sped up in each, for its caption
        self.marks = {}  # name: time, for reel.py and chief_reel.py, which cut their scenes between them
        self.layouts = {}  # name: where the panes were then (look), which those scripts point their camera at
        self.private_at = []  # times a screen read here showed your login name or full name (PRIVATE)
        self.looks = []  # (just before, just after, whether it showed that name): every screen read here
        self.hidden = []  # (start, end): stretches of Claude's work that this script's animations leave out for it
        self.rec = None  # the ffmpeg that records the display, until stop()
        self.length = None  # seconds recorded, once stopped

    def mark(self, name):
        """Names this moment of the recording."""
        self.marks[name] = self.now()

    def look(self, name):
        """Notes under `name` where each pane is now, in cells: what `tos list-panes -j` says."""
        out = subprocess.run([str(self.tos), "list-panes", "-j"], env=self.env, capture_output=True, text=True,
                             check=True)
        self.layouts[name] = json.loads(out.stdout)

    def stop(self):
        """Ends the recording. Calling it again does nothing."""
        if self.rec is not None:
            self.length = self.now()
            self.rec.communicate(b"q", timeout=30)
            self.rec = None

    def highlight(self, seconds, factor=1):
        """Marks the next `seconds` of the recording for the short animation, at `factor` times the speed. The
        tour goes on as it would; the mark only says what to cut."""
        start = self.now()
        self.short.append((start, start + seconds, factor))

    @contextmanager
    def highlighting(self, factor):
        """Marks everything done inside the `with` for the short animation, sped up `factor` times."""
        start = self.now()
        yield
        self.short.append((start, self.now(), factor))

    def snap(self, weight=1):
        """Marks this moment's frame for the palette: the pictures, so they get colours enough not to band,
        and a few screens of text. A smooth gradient needs more colours, so it counts `weight` times."""
        self.snaps.append((self.now(), weight))

    def now(self):
        return time.monotonic() - self.t0

    def caption(self, text, pause=0.9):
        """Shows `text` under the terminal from now until the next caption, then waits for it to be read.
        `keys` in backquotes are drawn as keys."""
        self.captions.append((self.now(), text))
        time.sleep(pause)

    def xdo(self, *args):
        """Through XTEST, to the focused window: xterm ignores events sent to a window (allowSendEvents)."""
        subprocess.run(["xdotool", *args], env=self.env, check=True)

    def key(self, *keys, wait=0.6, gap=0.12):
        for k in keys:
            self.xdo("key", k)
            time.sleep(gap)
        time.sleep(wait)

    def type(self, text, wait=0.4):
        self.xdo("type", "--delay", "70", text)
        time.sleep(wait)

    def screen(self):
        """The focused pane's text."""
        before = self.now()
        text = subprocess.run([str(self.tos), "dump-screen"], env=self.env, capture_output=True, text=True).stdout
        self.looks.append((before, self.now(), shows_private(text)))
        if self.looks[-1][2]:
            self.private_at.append(self.now())
        return text

    def wait_screen(self, cond, what, timeout):
        end = time.monotonic() + timeout
        while time.monotonic() < end:
            if cond(self.screen()):
                return
            time.sleep(0.3)
        raise RuntimeError(f"timed out after {timeout:.0f} s waiting for {what}")

    def wait_for_claude(self, made, timeout=300):
        """Waits until Claude has written `made` and stopped: no "esc to interrupt", and the screen still for 1.5 s
        (the spinner and its timer change it every second while it works). Shown sped up, and the caption from
        just before says by how much.

        While Claude works it can show your login name (see private_words). The stretches when it did go to
        `hidden`, from the last look that was clean to the next one that is, unless the name is still there when
        Claude stops: the scenes after it would show it too, so nothing is cut, and main() warns."""
        start = self.now()
        end = time.monotonic() + timeout
        last = None
        clean_at, dirty_from, hidden = start, None, []
        while True:
            if time.monotonic() > end:
                raise RuntimeError(f"Claude hadn't finished after {timeout} s")
            time.sleep(1.5)
            before = self.now()
            screen = self.screen()
            if shows_private(screen):
                dirty_from = clean_at if dirty_from is None else dirty_from
            else:
                if dirty_from is not None:
                    hidden.append((dirty_from - 0.2, self.now() + 0.2))
                dirty_from, clean_at = None, before
            if made.exists() and "esc to interrupt" not in screen and screen == last:
                break
            last = screen
        took = self.now() - start
        if dirty_from is None:
            self.hidden += hidden
            took -= sum(b - a for a, b in hidden)
        if "Esc to cancel" in screen:  # a question Claude asks afterwards
            self.key("Escape", wait=0.5)
        self.factors = {"full": max(2, round(took / CLAUDE_SHOWN)), "short": max(4, round(took / CLAUDE_SHOWN_SHORT))}
        self.fast.append((start, self.now(), self.factors["full"]))
        self.short.append((start, self.now(), self.factors["short"]))


def start(d):
    """`tos attach` from a plain shell, then a finder tab on the sample folder."""
    d.caption("`tos attach` starts a session, or goes back to the one running", pause=1.0)
    d.type("tos attach")
    d.key("Return", wait=1.4)
    d.caption("`tos finder` opens a finder tab on this folder", pause=0.4)
    d.type("tos finder")
    d.key("Return", wait=0.6)
    d.highlight(1.6)
    time.sleep(1.6)


def tour(d):
    """A walk down the files, from the plans folder at the top of the list, which is selected. The folder lists
    plans/, index.html, the video (mandelbrot.mp4 or movie.mp4), notes.docx, overheads.xlsx, README.md,
    report.pdf, sales.csv and the picture (sunset.png or snapshot.png), in that order.

    The short animation takes the web page, the spreadsheet, the PDF page and the picture from here: no video,
    Word file, README.md or CSV grid. Each mark starts after the `↓` that reaches its file, so no frame of the
    file before it shows."""
    d.key("Down", wait=0.2)
    d.highlight(2.2)
    # Longer than the mark: the recording runs a few frames behind these times, so a key pressed as a mark ends
    # would show in the short animation.
    d.caption("`↓` moves down the files · HTML shows as formatted text", pause=2.7)
    d.snap()

    d.key("Down", wait=0.2)
    d.caption("Videos show their length, size and a frame", pause=1.2)
    d.snap(weight=2)
    time.sleep(1.2)

    d.key("Down", wait=0.2)
    d.caption("Word documents show as Markdown", pause=2.2)

    d.key("Down", wait=0.2)
    d.highlight(2.0)
    d.caption("Spreadsheets show as a table", pause=2.0)
    d.snap()
    d.caption("`→` focuses the preview · `]` shows the next sheet")
    d.key("Right", wait=0.4)
    d.key("bracketright", wait=1.8)
    d.key("bracketleft", "Left", wait=0.5)

    d.key("Down", wait=0.2)
    d.caption("Markdown is rendered", pause=2.0)

    d.key("Down", wait=0.2)
    d.caption("PDFs show their text", pause=1.8)
    d.caption("`→` `t` shows the pages as images · `]` next page")
    d.key("Right", wait=0.3)
    d.highlight(2.2)
    d.key("t", wait=1.5)
    d.snap()
    time.sleep(0.9)
    d.key("bracketright", wait=2.2)
    d.key("t", wait=0.4)
    d.key("Left", wait=0.2)

    d.key("Down", wait=0.2)
    d.caption("CSV shows as a table", pause=1.8)
    d.caption("`→` `Enter` opens the grid · `v` selects cells · `y` copies them")
    d.key("Right", "Return", wait=1.0)
    d.key("Down", "Down", gap=0.15, wait=0.2)
    d.key("v", wait=0.4)
    d.key("Down", "Down", "Right", gap=0.2, wait=0.6)
    d.key("y", wait=1.6)
    d.key("q", wait=0.8)
    d.key("Left", wait=0.2)

    d.key("Down", wait=0.2)
    d.highlight(2.6)
    d.caption("Images show for real in kitty, iTerm2, WezTerm, Ghostty or xterm", pause=1.5)
    d.snap(weight=3)
    time.sleep(1.9)


def body_rows(screen):
    """The lines of a preview pane's text under its first line, which is the header or the top of the frame (both
    name the file), without the frame's sides and bottom."""
    rows = [row.strip() for row in screen.splitlines()[1:]]
    return [row.strip("│").strip() for row in rows if not row.startswith("└")]


def word_to_find(screen, most=3):
    """A word to find in the plan that a pane shows (the docs pane, or the finder's preview), and how many `j`s
    then select the rest of its step, `most` at most: (word, lines). Claude words its plan differently every
    run, so the word comes from the screen: a word of five letters or more in a numbered step that appears
    nowhere above its line, so that `/` and the word find it there first, and `v` starts on that line. A step
    whose first line has such a word is preferred (the third, else the second, fourth, first or fifth): the
    copy then starts at the step's number. With no such word, ("plan", 2)."""
    # In the docs pane the first of these rows is the open file's header, which then counts as text above.
    rows = body_rows(screen)
    starts = {}  # a step's number: the row it starts on
    for i, row in enumerate(rows):
        number = row.split(".")[0].split(")")[0]
        if number.isdigit() and row[len(number):len(number) + 1] in (".", ")"):
            starts.setdefault(int(number), i)
    steps = []  # (first row, last row), in the order they are tried
    for step in (3, 2, 4, 1, 5):
        if step in starts:
            end = starts[step]
            # The step's wrapped lines, up to a blank line or the next step.
            while end + 1 < len(rows) and rows[end + 1] and end + 1 not in starts.values():
                end += 1
            steps.append((starts[step], end))

    def new_word(i):
        above = " ".join(rows[:i]).lower()
        for word in "".join(c if c.isalpha() else " " for c in rows[i]).split():
            if len(word) >= 5 and word.isascii() and word.lower() not in above:
                return word.lower()

    later = [(i, end) for first, end in steps for i in range(first + 1, end + 1)]
    for i, end in steps + later:
        if word := new_word(i):
            return word, min(end - i, most)
    return "plan", 2


def lines_to_first_step(screen, name):
    """For reel.py, whose tour copies from the docs pane. How many `j`s take a selection from the plan's first
    line to the end of its first numbered step, in the docs pane's text: the title line (which names the file
    while following, as in `/plans/online-orders.md · 1 of 2 · following · Esc lists`, cut off where the pane
    ends), the header line of the file `name`, then the file, rendered. 2 if there's no numbered step on
    screen."""
    rows = screen.splitlines()
    top = next((i + 1 for i, r in enumerate(rows) if i > 0 and name in r and "following" not in r
                and not r.lstrip().startswith("/")), None)
    if top is None:
        return 2
    for i in range(top, len(rows)):
        if rows[i].lstrip().startswith(("1.", "1)")):
            end = i
            # The step's wrapped lines: indented, up to a blank line or the next step.
            while end + 1 < len(rows) and rows[end + 1].startswith(" ") and rows[end + 1].strip() \
                    and not rows[end + 1].lstrip()[:2].rstrip(".)").isdigit():
                end += 1
            return min(end - top, 12)
    return 2


def claude(d, folder):
    """A new tab, `tos claude` writing the plan into plans/ there, which opens in the docs pane on the tab's
    right; a few of its lines found and copied in the docs pane and pasted into Claude's prompt; then back to
    the finder's tab. A caption's {factor} is filled in for each animation, as each speeds Claude up
    differently."""
    with d.highlighting(3):
        d.caption("`Ctrl+t` `n` opens a new tab")
        d.key("ctrl+t", gap=0.3, wait=0)
        d.key("n", wait=1.0)
        d.caption("`tos claude` starts Claude Code, with tos's docs pane", pause=0.3)
        d.type("tos claude")
        d.key("Return", wait=0.5)
        d.wait_screen(lambda s: "❯" in s, "Claude's prompt", timeout=30)
        time.sleep(1.2)
    with d.highlighting(4):
        d.caption("Ask it for a plan, in a folder of plans", pause=0.3)
        d.type(PLAN_PROMPT, wait=0.8)
        d.key("Return", wait=0)
    d.caption("Claude writes the plan, and the docs pane opens it (sped up {factor}×)", pause=0)
    d.wait_for_claude(folder / PLAN)
    d.highlight(2.6)
    d.caption("Done: the plan shows beside Claude, rendered", pause=0.5)
    d.snap()
    time.sleep(3.0)

    copy_from_the_docs_pane(d)

    with d.highlighting(2):
        d.caption("`Ctrl+t` `Tab` goes back to the finder")
        d.key("ctrl+t", gap=0.3, wait=0)
        d.key("Tab", wait=0.2)
        d.key("Escape", wait=1.2)


def copy_from_the_docs_pane(d):
    """In Claude's tab, with the plan open in the docs pane: over to the pane; `/` finds a word of the plan
    there; `v` `j` `y` copy the lines of that step; back to Claude, where they are pasted into its prompt (and
    not sent). The pane is about 38 columns wide, so a step takes more lines there than in the finder."""
    with d.highlighting(2):
        d.caption("`Ctrl+p` `→` `Esc` moves to the docs pane")
        d.key("ctrl+p", gap=0.3, wait=0)
        d.key("Right", "Escape", wait=0.8)
    word, more = word_to_find(d.screen(), most=7)
    with d.highlighting(1.5):
        d.caption("`/` finds a word in the plan · `Enter` keeps the matches", pause=0.4)
        d.type("/" + word, wait=0.9)
        d.key("Return", wait=0.9)
    with d.highlighting(1.5):
        d.caption("`v` selects the found line · `j` adds more · `y` copies them", pause=0.4)
        d.key("v", wait=0.5)
        d.key(*["j"] * more, gap=0.22, wait=0.6)
        d.key("y", wait=1.5)
    d.snap()

    with d.highlighting(2):
        d.caption("`Ctrl+p` `←` `Esc` goes back to Claude")
        d.key("ctrl+p", gap=0.3, wait=0)
        d.key("Left", "Escape", wait=0.6)
    with d.highlighting(1.5):
        d.caption("`Ctrl+Shift+v` pastes the lines into Claude's prompt", pause=0.3)
        at = len(d.captions) - 1
        d.key("ctrl+shift+v", wait=1.6)
        # Claude folds a paste of several lines into "[Pasted text #1 +5 lines]"; the same paste again unfolds
        # it.
        if "[Pasted text" in d.screen():
            d.captions[at] = (d.captions[at][0], "`Ctrl+Shift+v` pastes the lines · again unfolds them")
            d.key("ctrl+shift+v", wait=2.2)
        else:
            time.sleep(1.4)
    d.snap()


def plan_without_claude(d, folder):
    """--no-claude: the plan appears as if Claude had written it, so the finder's part can be tried."""
    (folder / PLAN).parent.mkdir(exist_ok=True)
    (folder / PLAN).write_text(PLAN_STAND_IN)
    d.caption("(--no-claude: the script writes the plan into plans/)", pause=1.5)


def plan_in_the_finder(d):
    """In the finder, which is on the first file with the new folder above it: into the folder, where the plan
    is previewed, and out again, which leaves the folder selected."""
    name = Path(PLAN).name
    with d.highlighting(1.5):
        d.caption("`↑` selects plans, the folder Claude made", pause=0.5)
        d.key("Up", wait=1.3)
        d.caption("`→` goes into it: there's the plan, rendered", pause=0.4)
        d.key("Right", wait=0.4)
        d.wait_screen(lambda s: name in s, f"{name} in the finder's list", timeout=10)
        time.sleep(2.4)
    d.snap()
    with d.highlighting(1.5):
        d.caption("`←` goes back out of the folder", pause=0.4)
        d.key("Left", wait=1.3)


def free_display():
    for n in range(87, 120):
        if not Path(f"/tmp/.X11-unix/X{n}").exists() and not Path(f"/tmp/.X{n}-lock").exists():
            return f":{n}"
    sys.exit("no free X display between :87 and :119")


def wait_for(cond, what, timeout=10.0):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        if cond():
            return
        time.sleep(0.1)
    sys.exit(f"timed out waiting for {what}")


def claude_config(work, folder):
    """A Claude config folder of our own: your login, the notices you've already seen, and the sample folder
    trusted. The login's token must last the whole recording: a copy that refreshed it would sign out the
    original."""
    own = os.environ.get("CLAUDE_CONFIG_DIR")
    src = Path(own) if own else Path.home() / ".claude"
    creds = src / ".credentials.json"
    if not creds.is_file():
        sys.exit(f"no Claude login in {creds}; sign in to Claude Code, or use --no-claude")
    expires = json.loads(creds.read_text()).get("claudeAiOauth", {}).get("expiresAt", 0) / 1000
    if expires - time.time() < 30 * 60:
        sys.exit("your Claude login's token expires within 30 minutes; use Claude Code once to renew it, then run "
                 "this again")
    seen_path = src / ".claude.json" if own else Path.home() / ".claude.json"
    seen = json.loads(seen_path.read_text()) if seen_path.is_file() else {}
    cfg = {k: v for k, v in seen.items() if k not in CLAUDE_PRIVATE}
    cfg.update(hasCompletedOnboarding=True, autoUpdates=False,
               projects={str(folder): {"hasTrustDialogAccepted": True}})
    cfg.setdefault("theme", "dark")
    # "Teach auto mode about your environment?" after the first task.
    cfg["autoModeEnvSetup"] = {**cfg.get("autoModeEnvSetup", {}), "dismissed": True}
    dest = work / "claude"
    dest.mkdir(mode=0o700)
    shutil.copy(creds, dest / ".credentials.json")
    os.chmod(dest / ".credentials.json", 0o600)
    (dest / ".claude.json").write_text(json.dumps(cfg))
    return dest


def kill_leftovers(work, marker):
    """Ends every process started for the demo: those with `marker` in their environment (every child of the
    terminal, and the D-Bus services Ghostty starts) or working in the folder (such as a server Claude started).
    Then unmounts anything mounted in the folder, such as gvfs's."""
    for sig in (signal.SIGTERM, signal.SIGKILL):
        found = False
        for proc in Path("/proc").iterdir():
            if not proc.name.isdigit() or int(proc.name) == os.getpid():
                continue
            try:
                ours = marker in (proc / "environ").read_bytes().split(b"\0")
                if ours or os.readlink(proc / "cwd").startswith(str(work)):
                    os.kill(int(proc.name), sig)
                    found = True
            except (OSError, ValueError):
                pass
        if not found:
            break
        time.sleep(1)
    for line in Path("/proc/mounts").read_text().splitlines():
        point = line.split()[1]
        if point.startswith(str(work)):
            subprocess.run(["fusermount", "-u", point], stderr=subprocess.DEVNULL)


def terminal_command(name, folder, cols=COLS, rows=ROWS, font_size=10):
    """The terminal, `cols`×`rows` cells (8×17 pixels each at font size 10), Catppuccin Mocha, running bash in
    `folder`."""
    if name == "ghostty":
        # Its own D-Bus: Ghostty is a GTK app, and without a bus it starts one that outlives it. No single
        # instance, or it would hand the window to a Ghostty you have open.
        return ["dbus-run-session", "--", "ghostty", "--config-default-files=false", "--gtk-single-instance=false",
                "--window-decoration=false", "--theme=Catppuccin Mocha", f"--font-size={font_size}",
                f"--window-width={cols}", f"--window-height={rows}", "--cursor-style-blink=false",
                "--resize-overlay=never", "--confirm-close-surface=false", "--shell-integration=none",
                # No "Copied to clipboard" toast over the docs pane's part: tos says it already.
                "--app-notifications=no-clipboard-copy",
                f"--working-directory={folder}"]
    xrm = [f"XTerm*color{i}: {c}" for i, c in enumerate(ANSI)] + [
        "XTerm*numColorRegisters: 256",  # the default 16 garbles sixel colours (findings/2026-11-05-xterm-sixel.md)
        "XTerm*maxGraphicSize: 2000x2000",
        "XTerm*metaSendsEscape: true",  # Alt+s as Esc s, as other terminals send it
        "XTerm*cursorColor: " + FG,
    ]
    cmd = ["xterm", "-ti", "vt340", "-u8", "-fa", "DejaVu Sans Mono", "-fs", str(font_size),
           "-geometry", f"{cols}x{rows}+0+0", "-bg", BG, "-fg", FG, "-b", "0", "-bw", "0", "+sb"]
    for r in xrm:
        cmd += ["-xrm", r]
    return cmd


def caption_lines(text, width, draw, sans, mono):
    """`text` as one line of pieces, or two if it's too wide for a bar `width` pixels wide. A piece is
    (is a key, its text, its width): a `key` in backquotes, or a word with the space after it."""
    pieces = []
    for j, part in enumerate(text.split("`")):
        if j % 2:
            pieces.append((True, part, draw.textlength(part, font=mono) + KEY_PAD + KEY_GAP))
        else:
            pieces += [(False, word, draw.textlength(word, font=sans)) for word in re.findall(r"\S+\s*|\s+", part)]
    lines, used = [[]], 0
    for piece in pieces:
        if lines[-1] and used + piece[2] > width - 2 * CAPTION_MARGIN and len(lines) < 2:
            lines.append([])
            used = 0
        if not lines[-1] and not piece[0]:  # no space at the start of a line
            word = piece[1].lstrip()
            piece = (False, word, draw.textlength(word, font=sans))
        lines[-1].append(piece)
        used += piece[2]
    return lines


def render_captions(captions, width, out_dir):
    """One PNG per caption: the text, with `keys` drawn as keys. Returns the PNGs and the height they all have:
    CAPTION_H, or CAPTION_H2 if one of the captions takes two lines."""
    from PIL import Image, ImageDraw, ImageFont

    sans = ImageFont.truetype("DejaVuSans.ttf", CAPTION_SIZES[0])
    mono = ImageFont.truetype("DejaVuSansMono-Bold.ttf", CAPTION_SIZES[1])
    probe = ImageDraw.Draw(Image.new("RGB", (1, 1)))
    laid = [caption_lines(text, width, probe, sans, mono) for _, text in captions]
    height = CAPTION_H2 if any(len(lines) > 1 for lines in laid) else CAPTION_H
    out_dir.mkdir(exist_ok=True)
    paths = []
    for i, lines in enumerate(laid):
        img = Image.new("RGB", (width, height), "#11111b")
        d = ImageDraw.Draw(img)
        mids = [height // 2] if len(lines) == 1 else [height // 2 - 17, height // 2 + 17]
        for mid, line in zip(mids, lines):
            x = CAPTION_MARGIN
            for is_key, text, w in line:
                if is_key:
                    d.rounded_rectangle((x, mid - 15, x + w - KEY_GAP, mid + 15), radius=6, fill="#313244",
                                        outline="#6c7086")
                    d.text((x + KEY_PAD // 2, mid), text, font=mono, fill="#f9e2af", anchor="lm")
                else:
                    d.text((x, mid), text, font=sans, fill=FG, anchor="lm")
                x += w
            if x > width:
                print(f"caption too wide, even on two lines: {captions[i][1]!r}", file=sys.stderr)
        p = out_dir / f"caption{i:02}.png"
        img.save(p)
        paths.append(p)
    return paths, height


def make_palette(raw, snaps, caption_pngs, work):
    """The GIF's 256 colours, from the marked frames and the captions. A palette from every frame gives the
    pictures too few colours, as screens of text outnumber them, and their gradients band; dithering harder
    instead speckles the background (findings/2026-11-13-ghostty-demo.md)."""
    from PIL import Image

    parts = []
    for i, (t, weight) in enumerate(snaps):
        p = work / f"snap{i:02}.png"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-ss", f"{t:.2f}", "-i", str(raw), "-frames:v", "1", str(p)],
                       check=True)
        parts += [Image.open(p).convert("RGB")] * weight
    parts += [Image.open(p).convert("RGB") for p in caption_pngs]
    sheet = Image.new("RGB", (max(im.width for im in parts), sum(im.height for im in parts)))
    y = 0
    for im in parts:
        sheet.paste(im, (0, y))
        y += im.height
    sheet.save(work / "palette-source.png")
    palette = work / "palette.png"
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(work / "palette-source.png"),
                    "-vf", "palettegen=max_colors=256:stats_mode=full", str(palette)], check=True)
    return palette


def full_cuts(fast, length):
    """The whole recording, as stretches at normal speed and the sped-up ones between them."""
    cuts, t = [], 0.0
    for a, b, factor in fast:
        cuts += [(t, a, 1), (a, b, factor)]
        t = b
    return cuts + [(t, length + 1, 1)]


def without(cuts, hidden):
    """`cuts` without the stretches in `hidden` ((start, end), in order)."""
    out = []
    for a, b, factor in cuts:
        for h0, h1 in hidden:
            if h0 < b and h1 > a:
                if h0 - a > 0.05:
                    out.append((a, h0, factor))
                a = max(a, h1)
        if b - a > 0.05:
            out.append((a, b, factor))
    return out


def private_stretches(looks, length):
    """For reel.py and chief_reel.py, which leave these out of their videos: the stretches of the recording when
    your login name or full name was on the screen, as far as `looks` (Demo.looks) can tell. Each runs from the
    last look that was clean to the next one that is, or to the end of the recording (`length` seconds)."""
    out, clean_at, dirty_from = [], 0.0, None
    for before, after, dirty in looks:
        if dirty:
            dirty_from = clean_at if dirty_from is None else dirty_from
        else:
            if dirty_from is not None:
                out.append((max(dirty_from - 0.2, 0.0), after + 0.2))
            dirty_from, clean_at = None, before
    if dirty_from is not None:
        out.append((max(dirty_from - 0.2, 0.0), length))
    return out


def warn_if_private(demo):
    """Says so if a screen read during the recording showed your login name or full name, outside the stretches
    that `hidden` leaves out."""
    shown = [t for t in demo.private_at if not any(a <= t <= b for a, b in demo.hidden)]
    if shown:
        print(f"WARNING: your login name or full name was on the screen {len(shown)} times, from {shown[0]:.1f} "
              f"to {shown[-1]:.1f} s of the recording, in scenes that are not cut out. Look at the animations "
              "before you publish them, or record again.", file=sys.stderr)


def make_animation(raw, captions, cuts, snaps, length, size, out, work, factor=1):
    """Writes `out`, a WebP or a GIF by its extension, from the stretches in `cuts` ((start, end, factor), in
    order). WebP is lossless, so the pictures keep every colour; a GIF has 256, shared with the text
    (findings/2026-11-13-demo-webp.md). Returns the height of the caption bar it put under the terminal."""
    width, height = size
    captions = [(t, text.replace("{factor}", str(factor))) for t, text in captions]
    pngs, bar = render_captions(captions, width, work / out.name)
    inputs, chain = [], [f"[0]pad=iw:ih+{bar}:0:0:color=0x11111b[v0]"]
    for i, (png, (start, _)) in enumerate(zip(pngs, captions)):
        end = captions[i + 1][0] if i + 1 < len(captions) else length + 1
        inputs += ["-i", str(png)]
        chain.append(f"[v{i}][{i + 1}]overlay=0:{height}:enable='between(t,{start:.2f},{end:.2f})'[v{i + 1}]")
    last = f"v{len(pngs)}"
    if cuts != [(0.0, length + 1, 1)]:
        # Cut the stretches out, each at its speed, then join them. Captions are already on, at the times they
        # were recorded with.
        chain.append(f"[{last}]split={len(cuts)}" + "".join(f"[s{i}]" for i in range(len(cuts))))
        for i, (a, b, factor) in enumerate(cuts):
            chain.append(f"[s{i}]trim=start={a:.3f}:end={b:.3f},setpts=(PTS-STARTPTS)/{factor}[g{i}]")
        # Back to FPS frames a second: browsers show GIF frames shorter than 2/100 s as 1/10 s.
        chain.append("".join(f"[g{i}]" for i in range(len(cuts))) + f"concat=n={len(cuts)}:v=1:a=0,fps={FPS}[sped]")
        last = "sped"
    cmd = ["ffmpeg", "-v", "error", "-y", "-i", str(raw), *inputs]
    if out.suffix == ".webp":
        # Lossless, at a steady FPS: libwebp merges repeated frames into one that lasts longer by itself.
        chain.append(f"[{last}]fps={FPS}")
        cmd += ["-filter_complex", ";".join(chain),
                "-c:v", "libwebp_anim", "-lossless", "1", "-compression_level", "6", "-loop", "0", str(out)]
    else:
        palette = make_palette(raw, snaps, pngs, work)
        chain.append(
            # Repeated frames are dropped, but one a second is kept: the GIF's last frame would otherwise
            # flash by, as its delay comes from the next frame's time.
            f"[{last}]mpdecimate=hi=512:lo=128:frac=0.1:max={FPS}[m];"
            f"[m][{len(pngs) + 1}]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle"
        )
        cmd += ["-i", str(palette), "-filter_complex", ";".join(chain), "-fps_mode", "vfr", "-loop", "0", str(out)]
    subprocess.run(cmd, check=True)
    return bar


@contextmanager
def recording(tos, terminal="ghostty", cols=COLS, rows=ROWS, font_size=10, fps=FPS, screen="1280x800",
              use_claude=True, extra=(), keep=False, prepare=None):
    """Everything a recording needs, for this script and reel.py: the sample folder, a virtual display `screen`
    pixels big, the terminal on it (`cols`×`rows` cells at `font_size`) running bash in the folder, and an ffmpeg
    recording it at `fps` frames a second. Gives a Demo to drive it with, which also has:

        demo.folder   the sample folder          demo.raw    the recording, raw.mkv
        demo.work     the work folder            demo.size   the terminal's (width, height) in pixels

    Call demo.stop() when the tour is over, then make what you need from demo.raw: on the way out everything
    started here is ended and the work folder removed (or kept, with `keep`, without the copy of your Claude
    login).

    `prepare(home, env)`, if given, is called before the terminal starts: it can add files to the home folder and
    variables to `env`, and return the folder the terminal starts in instead of the sample folder."""
    # Sockets must stay under about 100 bytes, so the folder is short and in /tmp. mkdtemp makes it private.
    work = Path(tempfile.mkdtemp(prefix="tosdemo.", dir="/tmp"))
    home = work / "home"
    folder = home / "bakery"
    display = free_display()
    env = {
        "HOME": str(home),
        "PATH": f"{tos.parent}:{os.environ.get('PATH', '/usr/bin:/bin')}",
        "DISPLAY": display,
        "LANG": "C.UTF-8",
        "SHELL": "/bin/bash",
        "TOS_SOCKET_DIR": str(work / "sock"),
        "TOS_STATE_DIR": str(work / "state"),
        "TOS_NO_UPDATE_CHECK": "1",
        # GTK (Ghostty) without gvfs, which would mount a FUSE folder in HOME, or accessibility services.
        "GIO_USE_VFS": "local",
        "GTK_A11Y": "none",
        "NO_AT_BRIDGE": "1",
    }
    # Every process started for the demo inherits this, which is how kill_leftovers finds them.
    marker = f"TOS_SOCKET_DIR={env['TOS_SOCKET_DIR']}".encode()
    procs = []
    try:
        subprocess.run([sys.executable, str(HERE / "make_files.py"), str(folder), *extra], check=True,
                       stdout=subprocess.DEVNULL)
        (home / ".bashrc").write_text('PS1="\\[\\e[1;32m\\]~/bakery\\[\\e[0m\\] $ "\n')
        (home / ".sudo_as_admin_successful").touch()  # Ubuntu's bash.bashrc prints a sudo hint without it
        if use_claude:
            env["CLAUDE_CONFIG_DIR"] = str(claude_config(work, folder))
            env["DISABLE_AUTOUPDATER"] = "1"
        start_in = (prepare(home, env) if prepare else None) or folder

        procs.append(subprocess.Popen(["Xvfb", display, "-screen", "0", f"{screen}x24", "-nolisten", "tcp"],
                                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        wait_for(lambda: Path(f"/tmp/.X11-unix/X{display[1:]}").exists(), "Xvfb")
        # No command: the terminal runs bash, and the tour types `tos attach` into it.
        procs.append(subprocess.Popen(terminal_command(terminal, start_in, cols, rows, font_size), env=env, cwd=start_in,
                                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        # Ghostty also has an unmapped 1×1 window of the same class.
        window_class = "com.mitchellh.ghostty" if terminal == "ghostty" else "xterm"
        window = subprocess.run(["xdotool", "search", "--sync", "--onlyvisible", "--class", window_class], env=env,
                                check=True, capture_output=True, text=True).stdout.split()[0]
        info = subprocess.run(["xwininfo", "-id", window], env=env, capture_output=True, text=True).stdout
        size = tuple(int(line.split(":")[1]) for line in info.splitlines()
                     if line.strip().startswith(("Width:", "Height:")))
        subprocess.run(["xdotool", "windowfocus", "--sync", window], env=env, check=True)
        time.sleep(2.5)  # bash's prompt shows

        raw = work / "raw.mkv"
        t0 = time.monotonic()  # about when the first frame is taken; captions are timed from here
        rec = subprocess.Popen(
            ["ffmpeg", "-v", "error", "-y", "-f", "x11grab", "-draw_mouse", "0", "-framerate", str(fps),
             "-video_size", f"{size[0]}x{size[1]}", "-i", f"{display}+0,0",
             "-c:v", "libx264rgb", "-preset", "ultrafast", "-crf", "0", str(raw)],
            stdin=subprocess.PIPE, env=env)
        time.sleep(0.5)
        demo = Demo(env, t0, tos)
        demo.rec, demo.raw, demo.size, demo.work, demo.folder = rec, raw, size, work, folder
        try:
            yield demo
        finally:
            demo.stop()
    finally:
        subprocess.run([str(tos), "kill-all-sessions", "-y"], env=env,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for p in reversed(procs):
            p.terminate()
            try:
                p.wait(timeout=5)
            except subprocess.TimeoutExpired:
                p.kill()
        kill_leftovers(work, marker)
        if keep:
            # The copy of your Claude login isn't kept.
            shutil.rmtree(work / "claude", ignore_errors=True)
            print(f"kept {work}")
        else:
            shutil.rmtree(work, ignore_errors=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--tos", default=str(REPO / "target/release/tos"))
    ap.add_argument("--out", action="append",
                    help="an animation to write, .webp (lossless) or .gif; give it again for more "
                         "(default: docs/images/finder-demo.webp and .gif)")
    ap.add_argument("--short-out", action="append",
                    help="a short animation of the highlights (about 30 s) to write, .gif or .webp; give it again for "
                         "more (default, when --out isn't given either: docs/images/demo-short.gif)")
    ap.add_argument("--video", help="a video to show instead of the made-up one")
    ap.add_argument("--image", help="a picture, or a video's frame from 10%% in, to show instead of the made-up one")
    ap.add_argument("--no-claude", action="store_true",
                    help="leave Claude Code out: the script writes the plan itself, and nothing is copied")
    ap.add_argument("--terminal", choices=["ghostty", "xterm"], default="ghostty",
                    help="ghostty (kitty images, full colour; the default) or xterm (sixel images)")
    ap.add_argument("--keep", action="store_true", help="keep the work folder (raw video, captions)")
    args = ap.parse_args()
    outs = [Path(o) for o in args.out or [REPO / "docs/images/finder-demo.webp", REPO / "docs/images/finder-demo.gif"]]
    short_outs = [Path(o) for o in args.short_out or ([] if args.out else [REPO / "docs/images/demo-short.gif"])]
    for out in outs + short_outs:
        if out.suffix not in (".webp", ".gif"):
            sys.exit(f"{out}: the name must end in .webp or .gif")
    extra = []
    for flag, given in (("--video", args.video), ("--image", args.image)):
        if given:
            if not Path(given).expanduser().is_file():
                sys.exit(f"{given}: no such file")
            extra += [flag, str(Path(given).expanduser().resolve())]
    tos = Path(args.tos).resolve()
    if not tos.is_file():
        sys.exit(f"{tos} not found; run cargo build --release first")
    needs = ["Xvfb", "xdotool", "ffmpeg", "soffice", args.terminal]
    needs += ["dbus-run-session"] if args.terminal == "ghostty" else []
    needs += [] if args.no_claude else ["claude"]
    for prog in needs:
        if not shutil.which(prog):
            sys.exit(f"{prog} is needed")

    with recording(tos, terminal=args.terminal, use_claude=not args.no_claude, extra=extra, keep=args.keep) as demo:
        start(demo)
        if args.no_claude:
            plan_without_claude(demo, demo.folder)
        else:
            claude(demo, demo.folder)
        plan_in_the_finder(demo)
        tour(demo)
        demo.stop()
        length, size = demo.length, demo.size

        jobs = [(out, without(full_cuts(demo.fast, length), demo.hidden), demo.factors["full"]) for out in outs]
        jobs += [(out, without(demo.short, demo.hidden), demo.factors["short"]) for out in short_outs]
        for out, cuts, factor in jobs:
            out.parent.mkdir(parents=True, exist_ok=True)
            bar = make_animation(demo.raw, demo.captions, cuts, demo.snaps, length, size, out, demo.work, factor)
            shown = sum((min(b, length) - a) / f for a, b, f in cuts)
            print(f"{out}: {out.stat().st_size / 1e6:.1f} MB, {shown:.0f} s ({length:.0f} s recorded), "
                  f"{size[0]}x{size[1] + bar}")
        for a, b, f in demo.fast:
            print(f"  sped up {f}x: {a:.1f}-{b:.1f} s")
        for a, b in demo.hidden:
            print(f"  left out, as the screen showed your login name while Claude worked: {a:.1f}-{b:.1f} s")
        warn_if_private(demo)


if __name__ == "__main__":
    main()
