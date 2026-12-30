#!/usr/bin/env python3
"""tos chief: watch GitHub for PRs that need you and open a Claude tab for each, in a tos session.

  rev-N    your review was requested                 -> "Review PR #N."
  rerev-N  re-requested, or the author replied to you -> check your comments are resolved
  fix-N    reviewers commented on your own PR        -> address them, in that branch's worktree
  re-N     you were @mentioned on someone else's PR  -> draft a reply

Claude starts in your own clone (REPO_DIRS), so it uses the repo's CLAUDE.md and skills.
Each first message tells Claude to wait for you before posting or pushing.

With ISSUES_DIR set, it also works through a queue of issues: Markdown files you put in that folder's todo/,
each naming the folder Claude should start in, and the issues to solve before it, if any. Issues for different
folders are solved at the same time, and issues for the same folder one at a time.

  iss-NAME  the first issue in todo/ for its folder, once no other for that folder is open
                                                     -> "Solve the issue in FILE."

Commands:
  init [--from FOLDER]                       write your settings file if there's none; --from: bring prbot's over
  start [--dry-run] [--since ISO]            the session, with the poller in its own tab
  stop                                       close the poller's tab; open Claude tabs keep running
  check                                      what's installed and set up, and a test notification
  poll [--dry-run] [--once] [--since ISO]   poller loop (start runs it in a tab)
  new-job KIND N|URL [--repo OWNER/REPO]     open a tab by hand (KIND: review rereview fix reply)
  ls                                         chief's tabs and the queue
  threads N [--repo OWNER/REPO]              print a PR's reviews and comment threads
  cleanup [--dry-run]                        remove worktrees (and local branches) whose PR has merged
  run KIND REPO N [EXTRA...]                 internal: runs inside a tab
  run-issue FILE [--resume ID]               internal: runs inside an issue's tab
  hook EVENT                                 internal: Claude Code hook
"""
import argparse
import collections
import contextlib
import datetime as dt
import fcntl
import json
import os
import re
import shlex
import shutil
import string
import subprocess
import sys
import threading
import time
import traceback
import urllib.error
import urllib.parse
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))


def through_tos(argv):
    """Starts this again as `tos chief ARGS`, when this is tos's copy of the file and tos didn't start it.

    tos's copy has the file tos-path beside it, which holds the path of the tos that wrote both. That copy reads
    your settings where tos says, so started by its own file name it would look for them beside itself, find
    none, and poll with nothing to do and nothing said. And it does get started that way: the poller's command
    line is `python3 …/chief.py poll`, which a session restored by an older tos types back, and which the
    shell's history keeps. Returns when this isn't tos's copy: the tests' copy, or the repository's.
    Plan: docs/plans/2026-12-29-restored-poller-settings.md."""
    try:
        with open(os.path.join(HERE, "tos-path")) as f:
            wrote = f.read().strip()
    except OSError:
        return
    for tos in (wrote, shutil.which("tos")):
        if tos and os.path.isfile(tos) and os.access(tos, os.X_OK):
            try:
                os.execv(tos, [tos, "chief", *argv])
            except OSError:
                pass
    sys.exit(f"tos chief: {os.path.abspath(__file__)} is tos's copy of the script, which reads your settings "
             f"where tos says, and there's no tos at {wrote or 'the path in tos-path'} or on your PATH. "
             f"Start it with tos: tos chief {shlex.join(argv)}")


if __name__ == "__main__" and not os.environ.get("TOS_CHIEF_TOS"):
    through_tos(sys.argv[1:])

# `tos chief ARGS` writes this file to tos's data folder and runs it, and says where things are with three
# variables. Run directly (the tests, or by hand from the repository), everything is beside this file, as it
# was when this was chief. Plan: docs/plans/2026-12-27-chief-in-termos.md.
TOS = os.environ.get("TOS_CHIEF_TOS") or None  # the tos that started this
CONFIG_FILE = os.environ.get("TOS_CHIEF_CONFIG") or os.path.join(HERE, "chief.env")  # your settings
CONFIG_NAME = os.path.basename(CONFIG_FILE)  # how messages name it
STATE_DIR = os.environ.get("TOS_CHIEF_STATE") or HERE  # what the poller and the tabs write
SELF = [TOS, "chief"] if TOS else [sys.executable, os.path.abspath(__file__)]  # how other programs run this
CHIEF = "tos chief" if TOS else shlex.join(SELF)  # the same, as you and Claude type it
try:
    os.makedirs(STATE_DIR, exist_ok=True)
except OSError:
    pass
STATE_FILE = os.path.join(STATE_DIR, "state.json")
LOG_FILE = os.path.join(STATE_DIR, "chief.log")
CACHE = os.path.join(STATE_DIR, "cache")
API = os.environ.get("TOS_CHIEF_GITHUB_API") or "https://api.github.com"  # the variable is for tests
KINDS = {"review": "rev", "rereview": "rerev", "fix": "fix", "reply": "re"}
PRIORITY = ["review", "rereview", "fix", "reply"]

MESSAGES = {
    "review": "Review PR #{n}. Wait for me before posting anything to GitHub.",
    "rereview": "{intro} Pull the PR and check whether the author's replies and any new commits resolve my review "
                "comments (my last review was on commit {sha}; threads: {chief} threads {n}). "
                "Wait for me before posting anything to GitHub.",
    "fix": "Address the reviewers' comments on my PR #{n}. You're in its branch's worktree "
           "(threads: {chief} threads {n}).{note} Wait for me before pushing or posting anything to GitHub.",
    "reply": "I was mentioned on PR #{n}: {url} (threads: {chief} threads {n}). "
             "Draft my reply and wait for me before posting it.",
    "issue": 'Solve the issue in {file}. When you have finished, add a "## Result" section to that file saying '
             "what you changed. Wait for me before pushing or posting anything.",
}
# What a message can use, filled in when its tab starts. chief.env can replace each message (MESSAGE_REVIEW, ...).
PLACEHOLDERS = {
    "n": "the PR number",
    "url": "the comment you were mentioned in (reply)",
    "sha": "the commit your last review was on (rereview)",
    "intro": "why a rereview tab opened, as a sentence (rereview)",
    "note": "a sentence about the worktree's state, often empty (fix)",
    "chief": "this command, for {chief} threads {n}",
    "file": "the issue's file, with its folders (issue)",
    "title": "the issue's first heading (issue)",
}
# Always added after the message, from chief.env or not: closing the tab depends on it.
DONE_CLAUSE = (' When I say "close the tab", run {chief} done after everything else I asked for '
               "in that message (such as posting) has succeeded.")


# ---------------------------------------------------------------- config / log

def load_config():
    cfg = {"GH_USER": "", "POLL_SECS": "60", "MAX_JOBS": "3", "LAG_SECS": "300", "MUX": "", "SESSION": "",
           "ZELLIJ_SESSION": "", "CLAUDE_MODEL": "", "NTFY_TOPIC": "", "IGNORE_AUTHORS": "Copilot",
           "PERMISSION_MODE": "auto", "REPO_DIRS": "", "CLOSE_GRACE_SECS": "15", "CLAUDE_EFFORT": "",
           "ISSUES_DIR": "", "ISSUE_POLL_SECS": "5", "ISSUE_CLEAR_SECS": "60"}
    path = CONFIG_FILE
    if os.path.exists(path):
        with open(path) as f:
            for line in f:
                line = line.strip()
                if line and not line.startswith("#") and "=" in line:
                    k, v = line.split("=", 1)
                    v = v.strip()
                    if len(v) >= 2 and v[0] == v[-1] and v[0] in "\"'":  # one pair of quotes around it
                        v = v[1:-1]
                    cfg[k.strip()] = v
    return cfg


CFG = load_config()
# chief opens its tabs in tos. The variables tos sets in each pane: the pane's id, and its session's name.
PANE_VAR, SESSION_VAR = "TOS_PANE_ID", "TOS_SESSION"
OWN_SESSION = "chief"  # chief's own session, for start typed outside any session
STARTED_FILE = os.path.join(STATE_DIR, "started")  # where start put the poller: "tos", then the session
POLL_LOCK = os.path.join(STATE_DIR, "poller.lock")  # held while a poller runs, so a second one stops at once


def old_mux_setting(value):
    """What to say about the MUX line of a settings file, or None when there's nothing to say. Until tos 0.4.22
    chief could open its tabs in zellij too, and MUX chose. A line that asks for tos, or leaves it to chief, means
    what chief does anyway. Any other stops chief, so the tabs don't open where you aren't looking for them."""
    if value.strip().lower() in ("", "auto", "tos"):
        return None
    return (f"MUX={value} in {CONFIG_NAME}, but chief only opens its tabs in tos now. "
            f"Remove that line from {CONFIG_FILE}")


if old_mux_setting(CFG["MUX"]):
    sys.exit(f"tos chief: {old_mux_setting(CFG['MUX'])}")
SESSION_SETTING = (CFG["SESSION"] or CFG["ZELLIJ_SESSION"]).strip() or "auto"  # ZELLIJ_SESSION: its old name
# The tos session chief works in. Decided at the end of this file (use(choose())), once the helpers it needs
# are defined.
SESSION = None
OWNED = True  # chief may start and delete SESSION: its own, or one named in chief.env. Never one of your panes'.
WHY = ""  # how SESSION was chosen, for start and check


def pane_session():
    """The tos session of the pane this runs in, from the pane's variables, or None outside tos."""
    pane, session = os.environ.get(PANE_VAR), os.environ.get(SESSION_VAR)
    return session if pane and session else None


def started():
    """The session where start last put the poller, or None. The file's first line names the program, which is
    tos: a file that names zellij, from when chief opened its tabs there too, is ignored. A file from before
    sessions were remembered has only that line, and then the session was chief's own."""
    try:
        with open(STARTED_FILE) as f:
            lines = [line.strip() for line in f.read().splitlines()]
    except OSError:
        return None
    if not lines or lines[0] != "tos":
        return None
    return lines[1] if len(lines) > 1 and lines[1] else OWN_SESSION


def tos_program():
    """The tos program, or None if there's none. Started by `tos chief`, it is that tos, on PATH or not."""
    return TOS or shutil.which("tos")


def running_sessions():
    """The tos sessions that are running, not exited; none if tos isn't installed."""
    if not tos_program():
        return []
    r = run_tos("list-sessions", "-n")
    return [line.split()[0] for line in r.stdout.splitlines() if line.split() and "EXITED" not in line]


Choice = collections.namedtuple("Choice", "session owned why")


def choose(for_start=False):
    """The tos session chief works in. SESSION in chief.env always wins. With auto, in this order: where start
    last put the poller (except for start itself), the session of the pane this runs in, then chief's own
    session, outside any session."""
    old = None if for_start else started()
    here = pane_session()
    if SESSION_SETTING != "auto":
        return Choice(SESSION_SETTING, True, f"SESSION={SESSION_SETTING} in {CONFIG_NAME}")
    if old:
        return Choice(old, old == OWN_SESSION, "where start put it")
    if here:
        return Choice(here, here == OWN_SESSION, "you're in it")
    return Choice(OWN_SESSION, True, "outside any session, so chief's own")


def use(choice):
    global SESSION, OWNED, WHY
    SESSION, OWNED, WHY = choice


TOS_API = 2  # the oldest tos extension API chief works with: TOS_PANE_ID and TOS_SESSION came in API 2


def log(msg):
    line = f"{dt.datetime.now().strftime('%Y-%m-%d %H:%M:%S')}  {msg}"
    print(line, flush=True)
    try:
        with open(LOG_FILE, "a") as f:
            f.write(line + "\n")
    except OSError:
        pass


def die(msg):
    print(f"tos chief: {msg}", file=sys.stderr)
    sys.exit(1)


def repo_dirs():
    out = {}
    for pair in CFG["REPO_DIRS"].split(","):
        if "=" in pair:
            name, path = (s.strip() for s in pair.split("=", 1))
            out[name.lower()] = os.path.expanduser(path)
    return out


def repo_dir(repo):
    path = repo_dirs().get(repo.lower())
    return path if path and os.path.isdir(os.path.join(path, ".git")) else None


def default_repo():
    names = list(repo_dirs())
    return names[0] if len(names) == 1 else None


# ---------------------------------------------------------------- time

def now():
    return dt.datetime.now(dt.timezone.utc).replace(microsecond=0)


def iso(t):
    return t.astimezone(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def parse_ts(s):
    if not s:
        return None
    if len(s) == 10:
        s += "T00:00:00Z"
    return dt.datetime.fromisoformat(s.replace("Z", "+00:00")).astimezone(dt.timezone.utc)


# ---------------------------------------------------------------- GitHub

_token = None


def token():
    global _token
    if _token is None:
        r = subprocess.run(["gh", "auth", "token"], capture_output=True, text=True)
        if r.returncode != 0 or not r.stdout.strip():
            die("could not get a token from `gh auth token` - run `gh auth login`")
        _token = r.stdout.strip()
    return _token


class GHError(Exception):
    def __init__(self, status, body, url):
        super().__init__(f"HTTP {status} for {url}: {body[:500]}")
        self.status = status


def gh_request(method, path, body=None, params=None):
    url = path if path.startswith("http") else API + path
    if params:
        url += ("&" if "?" in url else "?") + urllib.parse.urlencode(params)
    data = json.dumps(body).encode() if body is not None else None
    for attempt in range(6):
        req = urllib.request.Request(url, data=data, method=method, headers={
            "Authorization": f"Bearer {token()}", "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28", "User-Agent": "tos-chief",
            **({"Content-Type": "application/json"} if data is not None else {})})
        try:
            with urllib.request.urlopen(req, timeout=60) as r:
                raw = r.read().decode("utf-8", errors="replace")
                return (json.loads(raw) if raw else None), r.headers
        except urllib.error.HTTPError as e:
            text = e.read().decode("utf-8", errors="replace")
            limited = e.code in (403, 429) and (e.headers.get("Retry-After") or e.headers.get("X-RateLimit-Remaining") == "0")
            if limited and attempt < 5:
                wait = int(e.headers.get("Retry-After") or int(e.headers.get("X-RateLimit-Reset", time.time() + 60)) - time.time())
                wait = max(5, min(wait, 900))
                log(f"rate limited; waiting {wait}s")
                time.sleep(wait)
                continue
            if e.code >= 500 and attempt < 5:
                time.sleep(2 ** attempt)
                continue
            raise GHError(e.code, text, url)
        except (urllib.error.URLError, TimeoutError):
            if attempt < 5:
                time.sleep(2 ** attempt)
                continue
            raise


def gh_get(path, **params):
    return gh_request("GET", path, params=params or None)[0]


def gh_get_all(path, **params):
    params.setdefault("per_page", 100)
    out, url, first = [], path, True
    while url:
        data, headers = gh_request("GET", url, params=params if first else None)
        first = False
        out.extend(data)
        m = re.search(r'<([^>]+)>;\s*rel="next"', headers.get("Link", "") or "")
        url = m.group(1) if m else None
    return out


def search_prs(q):
    return gh_get("/search/issues", q=q, sort="updated", order="desc", per_page=100)["items"]


def repo_of(item):
    return item["repository_url"].split("/repos/", 1)[1]


def me():
    if not CFG["GH_USER"]:
        CFG["GH_USER"] = gh_get("/user")["login"]
    return CFG["GH_USER"]


def from_human(user):
    login = user["login"].lower()
    ignored = {a.strip().lower() for a in CFG["IGNORE_AUTHORS"].split(",") if a.strip()}
    return login != me().lower() and login not in ignored and user.get("type") != "Bot" and not login.endswith("[bot]")


def mentions_me(text):
    unquoted = "\n".join(l for l in (text or "").splitlines() if not l.lstrip().startswith(">"))
    return bool(re.search(r"(?<![\w-])@" + re.escape(me()) + r"(?![\w-])", unquoted, re.I))


REVIEWED_AT_RE = re.compile(r"Reviewed at:\s*`([0-9a-f]{7,40})`", re.I)  # the PR template's review line


def my_latest_review(repo, n):
    """Your latest review: a submitted GitHub review, or any comment you posted in the PR conversation (reviews
    often go up as plain comments). Returns {"submitted_at": newest of those, "commit_id": the newest one's commit
    that's known (a review's commit, or a comment's `Reviewed at:` line), else the PR's head at that time}."""
    mine = me().lower()
    items = [(r["submitted_at"], r["commit_id"]) for r in gh_get_all(f"/repos/{repo}/pulls/{n}/reviews")
             if r["user"]["login"].lower() == mine and r.get("submitted_at")]
    for c in gh_get_all(f"/repos/{repo}/issues/{n}/comments"):
        if c["user"]["login"].lower() == mine:
            m = REVIEWED_AT_RE.search(c.get("body") or "")
            items.append((c["created_at"], m.group(1) if m else None))
    if not items:
        return None
    items.sort(key=lambda i: parse_ts(i[0]))
    when = items[-1][0]
    commit = next((sha for _, sha in reversed(items) if sha), None)
    if not commit or len(commit) < 40:
        commits = gh_get_all(f"/repos/{repo}/pulls/{n}/commits")
        if commit:  # a short sha from a comment: use the full one when it's in the PR
            commit = next((c["sha"] for c in commits if c["sha"].startswith(commit.lower())), commit)
        elif commits:  # no commit given: the newest PR commit made before the comment (dates can lie after a rebase)
            before = [c for c in commits if parse_ts(c["commit"]["committer"]["date"]) <= parse_ts(when)]
            commit = (before or commits)[-1]["sha"]
    return {"submitted_at": when, "commit_id": commit or ""}


# ---------------------------------------------------------------- discovery

def task(kind, repo, n, title, keys, extra=(), trigger_at=None):
    """A job. rereview's extra is [your last review's commit, reason, links...]; reason is request, reply,
    request+reply or manual. trigger_at is when the newest request or comment behind the job happened."""
    return {"kind": kind, "repo": repo, "number": n, "title": title, "keys": list(keys), "extra": list(extra),
            "trigger_at": trigger_at}


def merge_tasks(x, t):
    """Two jobs for the same PR become one: the higher-priority kind wins, and what triggered both is kept."""
    keep = min(x, t, key=lambda y: PRIORITY.index(y["kind"]))
    m = dict(keep, title=t["title"], keys=sorted(set(x["keys"]) | set(t["keys"])), notified=x.get("notified", False),
             trigger_at=max(x.get("trigger_at") or "", t.get("trigger_at") or "") or None)
    if x["kind"] == t["kind"] == "fix":
        m["extra"] = (x["extra"] + t["extra"])[-10:]
    elif x["kind"] == t["kind"] == "rereview":
        reason = lambda e: set((e[1] if len(e) > 1 else "request").split("+"))
        m["extra"] = [t["extra"][0], "+".join(sorted(reason(x["extra"]) | reason(t["extra"]))),
                      *(x["extra"][2:] + t["extra"][2:])[-10:]]
    elif x["kind"] == t["kind"]:
        m["extra"] = t["extra"]
    return m


def latest_request_event(repo, n):
    """The newest "review requested" event on the PR that's for you (or, failing that, for a team)."""
    evs = [e for e in gh_get_all(f"/repos/{repo}/issues/{n}/timeline") if e.get("event") == "review_requested"]
    mine = [e for e in evs if ((e.get("requested_reviewer") or {}).get("login") or "").lower() == me().lower()]
    pick = mine or [e for e in evs if e.get("requested_team")]
    return max(pick, key=lambda e: e["created_at"]) if pick else None


def author_replies(repo, n, author, after):
    """The PR author's comments posted after `after`: in the conversation, or replies in inline threads you're in."""
    out = []
    rcs = gh_get_all(f"/repos/{repo}/pulls/{n}/comments")
    root = lambda c: c.get("in_reply_to_id") or c["id"]
    my_threads = {root(c) for c in rcs if c["user"]["login"].lower() == me().lower()}
    for c in rcs:
        if c["user"]["login"].lower() == author and root(c) in my_threads and parse_ts(c["created_at"]) > after:
            out.append((f"review_comment:{c['id']}", c["html_url"], c["created_at"]))
    for c in gh_get_all(f"/repos/{repo}/issues/{n}/comments", since=iso(after)):
        if c["user"]["login"].lower() == author and parse_ts(c["created_at"]) > after:
            out.append((f"issue_comment:{c['id']}", c["html_url"], c["created_at"]))
    return sorted(out, key=lambda a: a[2])


def i_commented_after(repo, n, t):
    """True if you posted any comment on the PR after time t."""
    for path in (f"/repos/{repo}/issues/{n}/comments", f"/repos/{repo}/pulls/{n}/comments"):
        if any(c["user"]["login"].lower() == me().lower() and parse_ts(c["created_at"]) > t
               for c in gh_get_all(path, since=iso(t))):
            return True
    return False


def new_activity(repo, n, since, only_mentions):
    """Comments and reviews on PR n since `since`, from other people. Returns [(key, url, created_at)]."""
    out = []
    s = iso(since)
    for c in gh_get_all(f"/repos/{repo}/issues/{n}/comments", since=s):
        if from_human(c["user"]) and (not only_mentions or mentions_me(c.get("body"))):
            out.append((f"issue_comment:{c['id']}", c["html_url"], c["created_at"]))
    for c in gh_get_all(f"/repos/{repo}/pulls/{n}/comments", since=s):
        if from_human(c["user"]) and (not only_mentions or mentions_me(c.get("body"))):
            out.append((f"review_comment:{c['id']}", c["html_url"], c["created_at"]))
    for r in gh_get_all(f"/repos/{repo}/pulls/{n}/reviews"):
        ts = parse_ts(r.get("submitted_at"))
        if ts and ts >= since and from_human(r["user"]) and r["state"] != "PENDING":
            if only_mentions and not mentions_me(r.get("body")):
                continue
            if not only_mentions and r["state"] == "APPROVED" and not (r.get("body") or "").strip():
                continue  # a bare approval needs nothing from you
            out.append((f"review:{r['id']}", r["html_url"], r["submitted_at"]))
    return out


def discover(state):
    since = parse_ts(state["last_check"]) - dt.timedelta(seconds=int(CFG["LAG_SECS"]))
    since_q = since.strftime("%Y-%m-%dT%H:%M:%S+00:00")
    seen = state.setdefault("seen", {})
    base = "is:pr is:open archived:false"
    found = {}  # (repo, n) -> task; one task per PR, highest priority wins

    def add(t):
        k = (t["repo"], t["number"])
        found[k] = merge_tasks(found[k], t) if k in found else t

    # 1) review requested: each request event fires once. Never reviewed -> rev; reviewed before -> rerev
    for it in search_prs(f"{base} review-requested:@me"):
        repo, n = repo_of(it), it["number"]
        ev = latest_request_event(repo, n)
        key = f"req_event:{ev['id']}" if ev else f"req_pending:{repo}#{n}"
        if key in seen:
            continue
        if any(k.startswith(f"req:{repo}#{n}@") for k in seen):  # handled under the old commit-based key
            seen[key] = iso(now())
            continue
        when = ev["created_at"] if ev else iso(now())
        mine = my_latest_review(repo, n)
        if mine:
            add(task("rereview", repo, n, it["title"], [key], [mine["commit_id"], "request"], when))
        else:
            add(task("review", repo, n, it["title"], [key], [], when))

    # 2) the PR author answered your review: new comments after your latest review, in the conversation
    #    or in inline threads you're part of. Pushes alone don't trigger anything. A review can also be a plain
    #    comment you posted, so PRs you've only commented on are searched too.
    reviewed = {}
    for q in (f"{base} reviewed-by:@me -author:@me updated:>={since_q}", f"{base} commenter:@me -author:@me updated:>={since_q}"):
        for it in search_prs(q):
            reviewed[(repo_of(it), it["number"])] = it
    for (repo, n), it in reviewed.items():
        mine = my_latest_review(repo, n)
        if not mine:
            continue
        after = max(parse_ts(mine["submitted_at"]), since)
        new = [a for a in author_replies(repo, n, it["user"]["login"].lower(), after) if a[0] not in seen]
        if new:
            add(task("rereview", repo, n, it["title"], [a[0] for a in new],
                     [mine["commit_id"], "reply", *[a[1] for a in new][-10:]], new[-1][2]))

    # 3) reviewers commented on your own PR
    for it in search_prs(f"{base} author:@me updated:>={since_q}"):
        repo, n = repo_of(it), it["number"]
        new = [a for a in new_activity(repo, n, since, only_mentions=False) if a[0] not in seen]
        if new:
            new.sort(key=lambda a: a[2])
            add(task("fix", repo, n, it["title"], [a[0] for a in new], [a[1] for a in new][-10:]))

    # 4) @mentions on someone else's PR
    cands = {}
    for q in (f"{base} mentions:@me -author:@me updated:>={since_q}", f"{base} involves:@me -author:@me updated:>={since_q}"):
        for it in search_prs(q):
            cands[(repo_of(it), it["number"])] = it
    for (repo, n), it in cands.items():
        new = [a for a in new_activity(repo, n, since, only_mentions=True) if a[0] not in seen]
        if parse_ts(it["created_at"]) >= since and from_human(it["user"]) and mentions_me(it.get("body")) \
                and f"pr_body:{it['id']}" not in seen:
            new.append((f"pr_body:{it['id']}", it["html_url"], it["created_at"]))
        if new:
            new.sort(key=lambda a: a[2])
            add(task("reply", repo, n, it["title"], [a[0] for a in new], [new[-1][1]]))
    return list(found.values())


# ---------------------------------------------------------------- tos

# The variables the pane you type in may have: tos's, or zellij's if it is a zellij pane. They're left out when
# chief runs tos, so its session doesn't depend on where you typed start, and its tabs don't inherit the pane
# you typed it in. chief always names the session (-s), so it never needs them.
PANE_VARS = {PANE_VAR, SESSION_VAR, "ZELLIJ", "ZELLIJ_PANE_ID", "ZELLIJ_SESSION_NAME"}


def run_tos(*args):
    """Runs tos without the Claude variables or your pane's, so neither reaches its panes."""
    env = {k: v for k, v in clean_env().items() if k not in PANE_VARS}
    return subprocess.run([tos_program() or "tos", *args], capture_output=True, text=True, env=env)


def tos_action(*args, session=None):
    """Runs an action in chief's session, or in `session`."""
    return run_tos("-s", session or SESSION, "action", *args)


def session_running():
    return SESSION in running_sessions()


def ensure_session():
    """Starts chief's session in the background if it isn't running, with its first tab named home. A session taken
    from your pane is never started, deleted or renamed: if it isn't running, that's an error."""
    if session_running():
        return
    if not OWNED:
        raise RuntimeError(f"tos session '{SESSION}' isn't running, and chief doesn't start or delete your own "
                           f"sessions. Run {CHIEF} start in a session that's running")
    run_tos("delete-session", SESSION)
    run_tos("attach", "--create-background", SESSION)
    for _ in range(20):
        if session_running() and tos_action("list-tabs", "-j").returncode == 0:
            first = next(iter(list_tabs()), None)
            if first is not None:
                tos_action("rename-tab-by-id", str(first["tab_id"]), "home")
            return
        time.sleep(0.25)
    raise RuntimeError(f"could not start tos session {SESSION}")


def list_tabs():
    if not session_running():
        return []
    r = tos_action("list-tabs", "-j", "-s")
    try:
        return json.loads(r.stdout) if r.returncode == 0 else []
    except ValueError:
        return []


TAB_RE = re.compile(r"^(?:[*✓] )?(rev|rerev|fix|re)-(\d+)$")  # "* " = draft ready, "✓ " = closing


def chief_tabs():
    return [(t, TAB_RE.match(t["name"])) for t in list_tabs() if TAB_RE.match(t["name"])]


def tab_name(t):
    return f"{KINDS[t['kind']]}-{t['number']}"


def find_tab(name):
    return next((t for t, m in chief_tabs() if re.sub(r"^[*✓] ", "", t["name"]) == name), None)


def own_tab_id():
    """The tab this process runs in, found through its own pane; None outside the chief session.
    Never look a tab up by name here: another tab can have the same name."""
    pane = os.environ.get(PANE_VAR)
    if not pane or os.environ.get(SESSION_VAR) != SESSION:
        return None
    try:
        panes = json.loads(tos_action("list-panes", "-j", "-t").stdout)
    except ValueError:
        return None
    return next((p["tab_id"] for p in panes if not p.get("is_plugin") and str(p.get("id")) == pane), None)


def open_tab(name, folder, command):
    """Opens a tab named `name` that runs `command` in `folder`, and stays on the tab you're in."""
    ensure_session()
    focused = next((x["tab_id"] for x in list_tabs() if x.get("active")), None)
    r = tos_action("new-tab", "-n", name, "-c", folder, "--", *command)
    if r.returncode != 0:
        raise RuntimeError(f"tos new-tab failed: {r.stderr.strip()}")
    if focused is not None:  # don't pull you out of the tab you're in
        tos_action("go-to-tab-by-id", str(focused))


def spawn(t):
    open_tab(tab_name(t), repo_dir(t["repo"]), [*SELF, "run", t["kind"], t["repo"], str(t["number"]), *t["extra"]])


def desktop_notification(title, body):
    """The command that shows a desktop notification: osascript on macOS, notify-send elsewhere. The texts go in as
    arguments, never into the script, so quotes in a PR title can't break it."""
    if sys.platform == "darwin":
        return ["osascript", "-e", "on run argv", "-e",
                "display notification (item 2 of argv) with title (item 1 of argv)", "-e", "end run", title, body]
    return ["notify-send", "-a", "tos chief", title, body]


def notify(title, body=""):
    try:
        subprocess.run(desktop_notification(title, body), capture_output=True, timeout=5)
    except (OSError, subprocess.TimeoutExpired):
        pass
    if CFG["NTFY_TOPIC"]:
        try:
            urllib.request.urlopen(urllib.request.Request(
                f"https://ntfy.sh/{CFG['NTFY_TOPIC']}", data=body.encode(),
                headers={"Title": title.encode("ascii", "replace").decode()}), timeout=10).read()
        except Exception:
            pass


WHAT = {"review": "Review requested", "rereview": "Re-review (re-requested, or the author replied)",
        "fix": "New comments on your PR", "reply": "You were mentioned"}


def enqueue(state, t):
    """Add a job; if one for the same PR is already waiting, merge them (higher-priority kind wins)."""
    q = state.setdefault("queue", [])
    for i, x in enumerate(q):
        if (x["repo"], x["number"]) == (t["repo"], t["number"]):
            q[i] = merge_tasks(x, t)
            return
    q.append(t)


def revalidate(t):
    """Re-check a waiting job against the PR as it is now. Returns the job to open, or None to drop it."""
    repo, n = t["repo"], t["number"]
    pr = gh_get(f"/repos/{repo}/pulls/{n}")
    if pr["state"] != "open" and t["kind"] != "reply":
        return None
    if t["kind"] not in ("review", "rereview"):
        return t
    mine = my_latest_review(repo, n)
    trig = parse_ts(t.get("trigger_at")) if t.get("trigger_at") else None
    if trig is None:  # a job queued before this version: the old commit-based rule
        if mine and mine.get("commit_id") == pr["head"]["sha"]:
            return None
        return dict(t, kind="rereview", extra=[mine["commit_id"], "request"]) if mine else t
    if mine and parse_ts(mine["submitted_at"]) > trig:
        return None  # you've reviewed since the request or the author's reply
    if t["kind"] == "review":
        return dict(t, kind="rereview", extra=[mine["commit_id"], "request"]) if mine else t
    reason = t["extra"][1] if len(t["extra"]) > 1 else "request"
    if "request" not in reason and i_commented_after(repo, n, trig):
        return None  # you've already answered the author
    return dict(t, extra=[mine["commit_id"] if mine else t["extra"][0], *t["extra"][1:]])


def launch_pending(state):
    queue = state.setdefault("queue", [])
    tabs = chief_tabs()
    open_prs = {int(m.group(2)) for _, m in tabs}
    count = len(tabs)
    keep = []
    for t in queue:
        label = f"{t['repo']}#{t['number']}"
        if not repo_dir(t["repo"]):
            log(f"{label}: skipped, no clone for {t['repo']} in REPO_DIRS")
            continue
        if t["number"] in open_prs:  # hold it until that tab closes
            t["waiting"] = "its tab is open"
            if not t.get("notified"):
                t["notified"] = True
                log(f"{label}: new {t['kind']} activity; waiting for its open tab to close")
                notify(f"tos chief: more activity on {label}", "it opens when the current tab closes")
            keep.append(t)
            continue
        if count >= int(CFG["MAX_JOBS"]):
            t["waiting"] = "MAX_JOBS reached"
            keep.append(t)
            continue
        try:
            ready = revalidate(t)
        except Exception as e:
            log(f"{label}: could not re-check ({e}); will retry")
            keep.append(t)
            continue
        if ready is None:
            log(f"{label}: nothing left to do for {t['kind']}; dropped")
            continue
        try:
            spawn(ready)
            count += 1
            open_prs.add(ready["number"])
            log(f"opened tab {tab_name(ready)}: {ready['title']}")
            notify(f"tos chief: {WHAT[ready['kind']]} - {label}", ready["title"])
        except Exception as e:
            log(f"{label}: could not open tab ({e}); will retry")
            keep.append(t)
    state["queue"] = keep


# ---------------------------------------------------------------- the issue queue

# Issues are Markdown files in ISSUES_DIR, one each. The folder a file is in is its state: todo/ (waiting, first
# name first), doing/ (being solved in a tab of its own) and done/ (its tab closed). The poller moves the files.
# Plan: docs/plans/2026-12-27-issue-queue.md.
# A file's `depends:` line names the issues to solve before it: docs/plans/2026-12-27-issue-dependencies.md.
# Issues for different folders (`repo:`) are solved at the same time, and doing/ never holds two for the same
# folder: docs/plans/2026-12-27-one-issue-per-repository.md.
ISSUE_TAB_RE = re.compile(r"^(?:[*✓] )?(iss-[\w.-]+)$")  # "* " = Claude has finished its first pass, "✓ " = closing
ISSUE_SETTLE_SECS = 3  # a file changed more recently than this may still be being written


def is_chief_tab(name):
    """Whether `name` (without its "* " or "✓ ") is a tab chief opened: for a PR, or for an issue."""
    return bool(TAB_RE.match(name) or ISSUE_TAB_RE.match(name))


def issues_dir():
    """The issue queue's folder (ISSUES_DIR), or None when the queue is off."""
    path = CFG["ISSUES_DIR"].strip()
    return os.path.abspath(os.path.expanduser(path)) if path else None


def tilde(path):
    """`path` as you'd write it: with ~ for your home folder."""
    home = os.path.expanduser("~")
    return "~" + path[len(home):] if path == home or path.startswith(home + os.sep) else path


def issue_poll_secs():
    try:
        return max(1, int(CFG["ISSUE_POLL_SECS"]))
    except ValueError:
        return 5


def ensure_issue_dirs():
    """Makes the queue's three folders and its CLAUDE.md: how to write an issue, for the Claude you start in
    that folder. The CLAUDE.md is always the one that came with this tos: a file there with other text, from an
    older tos or changed by hand, is replaced, so that the guide matches the poller after an update."""
    root = issues_dir()
    for state in ("todo", "doing", "done"):
        os.makedirs(os.path.join(root, state), exist_ok=True)
    guide, ours = os.path.join(root, "CLAUDE.md"), os.path.join(HERE, "issues-CLAUDE.md")
    try:
        with open(ours, "rb") as f:
            text = f.read()
    except OSError:
        return  # no guide beside the script: leave the folder's file as it is
    try:
        with open(guide, "rb") as f:
            old = f.read()
    except OSError:
        old = None
    if old == text:
        return
    with open(guide, "wb") as f:
        f.write(text)
    if old is not None:
        log(f"issue queue: replaced {tilde(guide)} with the guide that comes with this tos")


def issue_files(state):
    """The issues in todo, doing or done, as paths in name order. Names start with a date, so that's oldest first."""
    folder = os.path.join(issues_dir(), state)
    try:
        names = sorted(n for n in os.listdir(folder) if n.endswith(".md") and not n.startswith("."))
    except OSError:
        return []
    return [os.path.join(folder, n) for n in names]


def front_matter(path):
    """({key: value} of the lines between the two `---` lines at the top of an issue file, the lines after them).
    Keys are in lower case. Read by hand: the standard library has no YAML."""
    with open(path, encoding="utf-8", errors="replace") as f:
        lines = f.read().splitlines()
    keys, body = {}, lines
    if lines and lines[0].strip() == "---":
        end = next((i for i, line in enumerate(lines[1:], 1) if line.strip() == "---"), None)
        if end is not None:
            body = lines[end + 1:]
            for line in lines[1:end]:
                key, _, value = line.partition(":")
                keys[key.strip().lower()] = value.strip()
    return keys, body


def read_issue(path):
    """(the folder Claude starts in, the title) of an issue file. The folder is the `repo:` line between the two
    `---` lines at the top; the title is the first `# ` heading, else the file's name."""
    keys, body = front_matter(path)
    repo = keys.get("repo", "").strip("\"'")
    if not repo:
        raise ChiefError("it has no `repo:` line between two `---` lines at the top")
    folder = os.path.abspath(os.path.expanduser(repo))
    if not os.path.isdir(folder):
        raise ChiefError(f"its repo, {repo}, isn't a folder")
    title = next((line[2:].strip() for line in body if line.startswith("# ")), "") or os.path.basename(path)[:-3]
    return folder, title


def issue_depends(path):
    """The file names on an issue file's `depends:` line, which is beside `repo:`: the issues that must be solved
    before this one. Names are separated by commas; a folder in front and a missing .md don't matter."""
    names = []
    for word in front_matter(path)[0].get("depends", "").strip("[]").split(","):
        name = os.path.basename(word.strip().strip("\"'"))
        if name:
            names.append(name if name.endswith(".md") else name + ".md")
    return names


def find_issue(name):
    """(todo, doing or done, the path) of the issue file called `name`, or (None, None). An issue waiting or being
    solved counts before one in done: a file moved back to todo isn't done."""
    for state in ("todo", "doing", "done"):
        path = os.path.join(issues_dir(), state, name)
        if os.path.isfile(path):
            return state, path
    return None, None


def has_result(path):
    """Whether an issue file has the "## Result" section that the Claude who solved it was asked to add."""
    try:
        return any(re.match(r"## Result\b", line) for line in front_matter(path)[1])
    except OSError:
        return False


class IssueSettling(Exception):
    """An issue file changed too recently to be read: it may still be being written."""


def next_issue(path, settle=True, trail=()):
    """The issue to start so that the issue in todo at `path` gets solved: `path` itself, or the first issue it
    depends on, by its `depends:` line, that is still in todo (and so on, through that issue's own line).
    A dependency is fulfilled once its file is in done with a "## Result" section. One that is being solved is
    returned as it is, a file in doing: there is nothing to start, only its tab to wait for.

    Raises ChiefError, saying why, when `path` can't start: its own top is wrong, or something it depends on can't
    be solved. Raises IssueSettling when a file on the way changed less than ISSUE_SETTLE_SECS ago (`settle`).
    `trail` is the issues that led here, to catch issues that depend on each other."""
    if settle and time.time() - os.path.getmtime(path) < ISSUE_SETTLE_SECS:
        raise IssueSettling(path)
    read_issue(path)
    trail = (*trail, os.path.basename(path))
    for name in issue_depends(path):
        if name in trail:
            circle = " -> ".join([*trail[trail.index(name):], name])
            raise ChiefError("it depends on itself" if len(trail) == 1 and name == trail[0] else
                             f"issues depend on each other: {circle}")
        state, dep = find_issue(name)
        if state == "done":
            if not has_result(dep):
                raise ChiefError(f"it depends on {name}, which is in done/ without a \"## Result\" section")
        elif state == "todo":
            try:
                return next_issue(dep, settle, trail)
            except ChiefError as e:
                raise ChiefError(f"it depends on {name}, which can't start: {e}") from None
        elif state == "doing":
            return dep
        else:
            raise ChiefError(f"it depends on {name}, which is in neither todo/ nor done/")
    return path


def issue_tab_name(path):
    """The tab of an issue file: iss- and the file's name without its date and .md, at most 24 characters of it."""
    slug = re.sub(r"[^\w.-]+", "-", re.sub(r"^[\d-]+", "", os.path.basename(path)[:-3]))
    return "iss-" + (slug.strip("-.")[:24].strip("-.") or "issue")


def move_issue(path, state):
    """Moves an issue file to todo, doing or done, and returns its new path. A name already there gets a number."""
    folder = os.path.join(issues_dir(), state)
    os.makedirs(folder, exist_ok=True)
    stem = os.path.basename(path)[:-3]
    dest, n = os.path.join(folder, stem + ".md"), 1
    while os.path.exists(dest):
        n += 1
        dest = os.path.join(folder, f"{stem}-{n}.md")
    os.replace(path, dest)
    return dest


def tabs_or_none():
    """The session's tabs, or None when they can't be listed. Not knowing isn't the same as there being none: the
    issue queue must never take a failed call for a closed tab. (A session always has a tab: the poller's.)"""
    try:
        r = tos_action("list-tabs", "-j", "-s")
        tabs = json.loads(r.stdout) if r.returncode == 0 else None
    except (ValueError, OSError):
        return None
    return tabs if isinstance(tabs, list) and tabs else None


def spawn_issue(path):
    folder, _ = read_issue(path)
    open_tab(issue_tab_name(path), folder, [*SELF, "run-issue", path])


def issue_plan(settle=True):
    """What to do with each issue in todo, in name order: a list of (the file, what, more).

      "start"  `more` is the issue to open a tab for: the file itself, or first an issue it depends on
      "wait"   `more` is the issue it waits for: one being solved, or one earlier in this list
      "skip"   `more` is why it can't start (see next_issue)

    An issue waits while another for the same folder (its `repo:`) is being solved or is about to start, so no
    two issues for one folder are solved at the same time. An issue that waits keeps its folder's place: a later
    issue for that folder waits for it, so the order within a folder is the order of the names. It also waits for
    an issue with the same tab name, since the tab's name is how the poller knows an issue is still being solved.
    The list stops at a file changed less than ISSUE_SETTLE_SECS ago (`settle`), to keep the order."""
    doing_dir = os.path.join(issues_dir(), "doing")
    held, tabs = {}, {}  # a folder, or a tab name -> the issue that has it
    for path in issue_files("doing"):
        tabs[issue_tab_name(path)] = path
        with contextlib.suppress(ChiefError, OSError):
            held[os.path.realpath(read_issue(path)[0])] = path
    plan = []
    for first in issue_files("todo"):
        try:
            path = next_issue(first, settle)  # `first`, or what it depends on
            folder, own = os.path.realpath(read_issue(path)[0]), os.path.realpath(read_issue(first)[0])
        except IssueSettling:
            break  # maybe still being written: look again next time
        except OSError:
            continue  # gone since it was listed
        except ChiefError as e:
            plan.append((first, "skip", str(e)))
            continue
        if os.path.dirname(path) == doing_dir:
            holder = path
        else:
            holder = held.get(folder) or tabs.get(issue_tab_name(path))
        if holder:
            plan.append((first, "wait", holder))
        else:
            plan.append((first, "start", path))
            held[folder] = tabs[issue_tab_name(path)] = path
        held.setdefault(own, first)
    return plan


def issues_step(memo, dry_run=False):
    """One look at the issue queue: an issue whose tab has closed goes to done, and each issue in todo that can
    start does: the first for its folder, after the issues its `depends:` line names (see issue_plan).

    `memo` is the poller's memory, and is never saved. "seen" holds the issues in doing whose tab this poller has
    seen open; "said" holds what it has already reported about a file in todo, so each thing is said once.
    Because "seen" starts empty, an issue found in doing with no tab after a restart (the session ended under it)
    starts again, instead of counting as done."""
    if not issues_dir():
        return
    seen, said = memo.setdefault("seen", set()), memo.setdefault("said", {})
    doing = issue_files("doing")
    if doing:
        tabs = tabs_or_none()
        if tabs is None:
            return
        names = {re.sub(r"^[*✓] ", "", t["name"]) for t in tabs}
        for path in doing:
            label = os.path.basename(path)
            if issue_tab_name(path) in names:
                seen.add(path)
            elif dry_run:
                continue
            elif path in seen:
                seen.discard(path)
                move_issue(path, "done")
                log(f"issue done: {label} (its tab closed)")
            else:
                move_issue(path, "todo")
                log(f"issue {label}: in doing with no tab (was it interrupted?); back in todo")
    for first, what, more in issue_plan():
        if what == "wait":
            continue
        if what == "skip":
            try:
                changed = os.path.getmtime(first)
            except OSError:
                continue
            label = os.path.basename(first)
            if said.get(first) != ("skipped", changed, more):  # again only once the file or the reason has changed
                said[first] = ("skipped", changed, more)
                log(f"issue {label} skipped: {more}")
                notify(f"tos chief: can't start issue {label}", more)
            continue
        path, label = more, os.path.basename(more)
        try:
            folder, title = read_issue(path)
        except (ChiefError, OSError):
            continue  # changed since the plan was made: the next look says why
        if dry_run:
            if said.get(path) != "dry-run":
                said[path] = "dry-run"
                log(f"[dry-run] would open {issue_tab_name(path)}: {title} (in {folder})")
            continue
        try:
            doing_path = move_issue(path, "doing")
        except OSError:
            continue  # gone since it was listed
        try:
            spawn_issue(doing_path)
        except Exception as e:
            back = move_issue(doing_path, "todo")
            if said.get(back) != "no tab":
                said[back] = "no tab"
                log(f"issue {label}: could not open its tab ({e}); will keep trying")
            return
        seen.add(doing_path)
        said.pop(path, None)
        said.pop(first, None)
        log(f"opened tab {issue_tab_name(doing_path)}: {title}"
            + (f" (first, because {os.path.basename(first)} depends on it)" if path != first else ""))
        notify(f"tos chief: started issue - {title}", folder)


# ---------------------------------------------------------------- Claude settings

# Variables a Claude session sets for the commands it runs. If they reach the session (chief started from inside
# Claude), every pane inherits them, and a `claude` started there thinks it's a child session: it doesn't save its
# transcript and points at the old session's socket. run_tos() leaves them out.
LEAKY_ENV = ("CLAUDECODE", "CLAUDE_CODE_CHILD_SESSION", "CLAUDE_CODE_SESSION_ID", "CLAUDE_CODE_BRIDGE_SESSION_ID",
             "CLAUDE_CODE_MESSAGING_SOCKET", "CLAUDE_CODE_MESSAGING_TOKEN", "CLAUDE_CODE_SESSION_ATTENDED",
             "CLAUDE_CODE_ENTRYPOINT", "CLAUDE_CODE_EXECPATH", "CLAUDE_CODE_SSE_PORT", "CLAUDE_PID", "CLAUDE_EFFORT")
def clean_env():
    return {k: v for k, v in os.environ.items() if k not in LEAKY_ENV}


SAFE_MODES = ("auto", "manual", "default", "acceptEdits", "plan")  # never bypassPermissions / dontAsk


def settings_file(issue=False):
    """Settings layered on your normal ones: chief's hooks, plus read-only commands allowed up front. No ask or
    deny rules (your choice, 2026-11-02): the permission mode decides everything else, and posting waits only
    on the first message's "Wait for me before posting".

    An issue's tab starts Claude as `tos claude`, whose own settings file holds the docs pane's hook. Claude Code
    uses only the last --settings it's given (docs/findings/2026-12-27-issue-queue.md), which is this one, so the
    issue's file carries that hook too, as crates/tos/src/agents.rs writes it."""
    hook = lambda ev: [{"hooks": [{"type": "command", "command": shlex.join([*SELF, "hook", ev])}]}]
    s = {
        "permissions": {
            "allow": [f"Bash({c}:*)" for c in ("gh pr view", "gh pr diff", "gh pr checks", "gh pr list",
                                               "gh issue view", f"{CHIEF} threads", f"{CHIEF} done")],
        },
        "hooks": {"Stop": hook("stop"), "Notification": hook("notification"), "UserPromptSubmit": hook("prompt")},
    }
    if issue:
        docs = shlex.join([tos_program() or "tos", "hook", "--agent", "claude"])
        s["hooks"]["PostToolUse"] = [{"matcher": "Write|Edit|MultiEdit|Bash",
                                      "hooks": [{"type": "command", "command": docs, "timeout": 10}]}]
        # The same command tells tos which conversation is open, so that a restarted session resumes it.
        s["hooks"]["SessionStart"] = [{"hooks": [{"type": "command", "command": docs, "timeout": 10}]}]
    os.makedirs(CACHE, exist_ok=True)
    path = os.path.join(CACHE, "claude-settings-issue.json" if issue else "claude-settings.json")
    with open(path, "w") as f:
        json.dump(s, f, indent=2)
    return path


# ---------------------------------------------------------------- fix-N worktrees

WORKTREES_FILE = os.path.join(STATE_DIR, "worktrees.json")  # worktrees used by fix tabs, for cleanup after merge


class ChiefError(Exception):
    pass


def git(cwd, *args, check=True):
    r = subprocess.run(["git", "-C", cwd, *args], capture_output=True, text=True)
    if check and r.returncode != 0:
        raise ChiefError(f"git {' '.join(args)} failed: {r.stderr.strip()[:400]}")
    return r.stdout.strip()


def has_local_branch(clone, branch):
    return subprocess.run(["git", "-C", clone, "show-ref", "--verify", "--quiet", f"refs/heads/{branch}"]).returncode == 0


def list_worktrees(clone):
    out, cur = [], {}
    for line in git(clone, "worktree", "list", "--porcelain").splitlines() + [""]:
        if not line:
            if cur:
                out.append(cur)
            cur = {}
        elif line.startswith("worktree "):
            cur["path"] = line[len("worktree "):]
        elif line.startswith("branch refs/heads/"):
            cur["branch"] = line[len("branch refs/heads/"):]
        elif line.startswith("locked"):
            cur["locked"] = True
    return out


def default_branch(clone):
    ref = git(clone, "symbolic-ref", "--short", "refs/remotes/origin/HEAD", check=False)
    return ref.split("/", 1)[1] if "/" in ref else "main"


def same_path(a, b):
    return os.path.realpath(a) == os.path.realpath(b)


@contextlib.contextmanager
def worktree_records():
    """worktrees.json, read-modify-write under a lock: the poller and the tabs both write it."""
    with open(WORKTREES_FILE + ".lock", "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        recs = {}
        if os.path.exists(WORKTREES_FILE):
            with open(WORKTREES_FILE) as f:
                recs = json.load(f)
        yield recs
        tmp = WORKTREES_FILE + ".tmp"
        with open(tmp, "w") as f:
            json.dump(recs, f, indent=2)
        os.replace(tmp, WORKTREES_FILE)


def prepare_fix_worktree(repo, n):
    """Find or create the worktree for PR n's source branch and bring it up to date when that's safe.
    Returns (path, note for Claude)."""
    clone = repo_dir(repo)
    pr = gh_get(f"/repos/{repo}/pulls/{n}")
    branch = pr["head"]["ref"]
    head_repo = ((pr["head"].get("repo") or {}).get("full_name") or "").lower()
    if branch in {"main", "master", default_branch(clone)}:
        raise ChiefError(f"PR #{n} comes from {branch!r}; refusing to work on the default branch")
    if head_repo != repo.lower():
        raise ChiefError(f"PR #{n} comes from a fork ({head_repo or 'deleted repo'}); fix tabs only support same-repo branches")
    git(clone, "fetch", "--quiet", "origin", f"+refs/heads/{branch}:refs/remotes/origin/{branch}")
    existing = next((w for w in list_worktrees(clone) if w.get("branch") == branch), None)
    if existing:
        path = existing["path"]
    else:
        path = os.path.join(clone, ".claude", "worktrees", re.sub(r"[^A-Za-z0-9._-]+", "-", branch).strip("-"))
        if os.path.exists(path):
            raise ChiefError(f"{path} already exists but isn't the worktree for {branch}")
        if has_local_branch(clone, branch):
            git(clone, "worktree", "add", "--quiet", path, branch)
        else:
            git(clone, "worktree", "add", "--quiet", "--track", "-b", branch, path, f"origin/{branch}")
        log(f"created worktree {path} for {branch} (PR #{n})")
    note = ""
    ahead, behind = map(int, git(path, "rev-list", "--left-right", "--count", f"HEAD...origin/{branch}").split())
    if git(path, "status", "--porcelain"):
        note = " Note: this worktree has uncommitted changes I made; don't commit them unless I say."
    elif ahead and behind:
        note = f" Note: the branch has diverged from origin/{branch} ({ahead} local commits, {behind} new on GitHub)."
    elif behind:
        git(path, "merge", "--ff-only", "--quiet", f"origin/{branch}")
    elif ahead:
        note = f" Note: the branch has {ahead} local commit(s) that aren't pushed yet."
    with worktree_records() as recs:
        old = recs.get(f"{repo}:{branch}", {})
        recs[f"{repo}:{branch}"] = {"repo": repo, "branch": branch, "pr": n, "path": path,
                                    "created_by_chief": old.get("created_by_chief", old.get("created_by_prbot", existing is None)),
                                    "since": old.get("since", iso(now()))}
    return path, note


def process_check_method():
    """How chief sees other processes' working folders: Linux's /proc, else lsof (macOS has it), else None."""
    if os.path.isdir("/proc/self"):
        return "proc"
    return "lsof" if shutil.which("lsof") else None


def process_cwds(method=None):
    """The working folder of each of your other processes, or None if there's no way to tell."""
    method = method or process_check_method()
    me = os.getpid()
    out = []
    if method == "proc":
        for pid in os.listdir("/proc"):
            if pid.isdigit() and int(pid) != me:
                try:
                    out.append(os.path.realpath(os.readlink(f"/proc/{pid}/cwd")))
                except OSError:
                    pass
        return out
    if method != "lsof":
        return None
    try:  # -F: one field per line, "p<pid>" then "n<folder>"
        r = subprocess.run(["lsof", "-a", "-u", str(os.getuid()), "-d", "cwd", "-Fpn"],
                           capture_output=True, text=True, timeout=30)
    except (OSError, subprocess.TimeoutExpired):
        return None
    pid = None
    for line in r.stdout.splitlines():
        if line.startswith("p") and line[1:].isdigit():
            pid = int(line[1:])
        elif line.startswith("n") and pid not in (None, me):
            out.append(os.path.realpath(line[1:]))
    return out if pid is not None else None  # nothing listed, not even lsof's caller: it didn't work


def processes_inside(path, method=None):
    """True if any process (a shell, an editor, a Claude session) has its working folder inside path; None if
    there's no way to tell."""
    path = os.path.realpath(path)
    cwds = process_cwds(method)
    if cwds is None:
        return None
    return any(cwd == path or cwd.startswith(path + os.sep) for cwd in cwds)


def cleanup_decision(repo, branch, path):
    """Whether a branch's worktree can go. Returns (action, pr, reason); action is remove, keep or wait."""
    clone = repo_dir(repo)
    prs = gh_get(f"/repos/{repo}/pulls", head=f"{repo.split('/')[0]}:{branch}", state="all", per_page=20)
    if any(p["state"] == "open" for p in prs):
        return "wait", None, "a PR from this branch is still open"
    merged = sorted((p for p in prs if p.get("merged_at")), key=lambda p: p["merged_at"])
    if not merged:
        return "keep", (prs[0] if prs else None), ("its PR was closed without merging" if prs else "no PR for this branch")
    pr = merged[-1]
    if same_path(path, clone):
        return "keep", pr, "it's your main clone"
    if not os.path.isdir(path):
        return "remove", pr, ""
    wt = next((w for w in list_worktrees(clone) if same_path(w["path"], path)), {})
    if wt.get("locked"):
        return "keep", pr, "the worktree is locked (git worktree unlock it to allow removal)"
    tip = git(clone, "rev-parse", "--verify", "--quiet", f"refs/heads/{branch}", check=False)
    if tip and tip != pr["head"]["sha"]:
        return "keep", pr, f"the branch has commits after what was merged ({tip[:7]}, merged {pr['head']['sha'][:7]})"
    if git(path, "status", "--porcelain"):
        return "keep", pr, "it has uncommitted changes or untracked files"
    if any(int(m.group(2)) == pr["number"] for _, m in chief_tabs()):
        return "keep", pr, "a chief tab for it is open"
    busy = processes_inside(path)
    if busy is None:
        return "keep", pr, "can't tell whether something is running inside it (no /proc, and lsof isn't installed)"
    if busy:
        return "keep", pr, "something is running inside it (a shell or Claude session?)"
    return "remove", pr, ""


def remove_worktree(repo, branch, path):
    clone = repo_dir(repo)
    if os.path.isdir(path):
        git(clone, "worktree", "remove", path)  # no --force: git refuses if anything is left
    git(clone, "worktree", "prune")
    if has_local_branch(clone, branch):
        git(clone, "branch", "-D", branch)  # -D: squash merges aren't "merged" to git; the tip check made it safe


def auto_cleanup():
    """Each poll: remove worktrees that fix tabs used, once their PR has merged and nothing would be lost."""
    if not os.path.exists(WORKTREES_FILE):
        return
    with worktree_records() as recs:
        for key, rec in list(recs.items()):
            try:
                action, pr, why = cleanup_decision(rec["repo"], rec["branch"], rec["path"])
                if action == "remove":
                    remove_worktree(rec["repo"], rec["branch"], rec["path"])
                    del recs[key]
                    log(f"removed worktree {rec['path']} and branch {rec['branch']} (PR #{pr['number']} merged)")
                    notify(f"tos chief: cleaned up {rec['branch']}", f"PR #{pr['number']} merged; worktree and local branch removed")
                elif action == "keep" and rec.get("warned") != why:
                    rec["warned"] = why
                    log(f"kept worktree {rec['path']}: {why}")
                    notify(f"tos chief: kept worktree for {rec['branch']}", why)
            except Exception as e:
                log(f"cleanup of {rec.get('path')} failed: {e}")


# ---------------------------------------------------------------- commands

def poller_running():
    """Whether a poller holds POLL_LOCK, in a tab or not."""
    try:
        with open(POLL_LOCK, "a") as f:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)  # let go as f closes
        return False
    except OSError:
        return True


def cmd_poll(a):
    lock = open(POLL_LOCK, "a")  # held until this exits
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        die(f"the poller is already running ({CHIEF} start says where)")
    state = json.load(open(STATE_FILE)) if os.path.exists(STATE_FILE) else {}
    if a.since:
        state["last_check"] = iso(parse_ts(a.since))
    state.setdefault("last_check", iso(now()))
    try:
        who = f"@{me()}"
    except (urllib.error.URLError, TimeoutError):  # after a reboot this can start before the network is up
        who = "whoever gh is logged in as (GitHub can't be reached yet)"
    log(f"poller started as {who}; activity after {state['last_check']} counts; every {CFG['POLL_SECS']}s"
        + (" [dry-run]" if a.dry_run else ""))
    memo = {}  # what this poller remembers of the issue queue: see issues_step

    def issues(forever=True):
        """The issue queue, on a thread of its own: it must keep moving while GitHub can't be reached, and a
        request that fails is tried again for half a minute before the loop below gives up on it."""
        while True:
            try:
                issues_step(memo, a.dry_run)
            except Exception:
                log("issue queue error:\n" + traceback.format_exc())
            if not forever:
                return
            time.sleep(issue_poll_secs())

    if issues_dir():
        try:
            ensure_issue_dirs()
            log(f"issue queue: {tilde(issues_dir())}; looked at every {issue_poll_secs()}s")
        except OSError as e:
            log(f"issue queue: can't make its folders in {issues_dir()}: {e}")
        if a.once:
            issues(forever=False)
        else:
            threading.Thread(target=issues, name="issue queue", daemon=True).start()
    while True:
        try:
            start = now()
            for t in discover(state):
                if a.dry_run:
                    log(f"[dry-run] would open {tab_name(t)} ({t['kind']}): {t['repo']}#{t['number']} {t['title']}")
                    continue
                for k in t["keys"]:
                    state["seen"][k] = iso(now())
                enqueue(state, t)
                log(f"new {t['kind']} job: {t['repo']}#{t['number']} {t['title']}")
            if not a.dry_run:
                launch_pending(state)
                auto_cleanup()
            state["last_check"] = iso(start)
            cutoff = now() - dt.timedelta(days=30)
            state["seen"] = {k: v for k, v in state.get("seen", {}).items() if parse_ts(v) > cutoff}
            if not a.dry_run:
                tmp = STATE_FILE + ".tmp"
                with open(tmp, "w") as f:
                    json.dump(state, f, indent=2)
                os.replace(tmp, STATE_FILE)
        except Exception:
            log("poll error:\n" + traceback.format_exc())
        if a.once:
            return
        time.sleep(int(CFG["POLL_SECS"]))


def tos_api():
    """The extension API version of the installed tos, from `tos --version` ("tos 0.3.1 (extension API 2)")."""
    try:
        r = subprocess.run([tos_program() or "tos", "--version"], capture_output=True, text=True, timeout=10)
    except (OSError, subprocess.TimeoutExpired):
        return None, "tos isn't installed"
    m = re.search(r"extension API (\d+)", r.stdout)
    return (int(m.group(1)) if m else None), (r.stdout.strip() or r.stderr.strip())


def tos_problem():
    """Why chief can't drive tos, or None if it can."""
    if not tos_program():
        return "tos isn't installed"
    api, version = tos_api()
    if api is None or api < TOS_API:
        return f"chief needs tos with extension API {TOS_API} or later, and this one says: {version}. Run: tos update"
    return None


POLLER_TAB = "tos-chief"  # the name of the poller's tab
OLD_POLLER_TABS = ("poller",)  # its names before, which a poller started by an older tos still runs under


def poller_tabs():
    """The tabs with the poller's name (tos-chief, or poller from an older tos), each with its panes, or None for
    the panes when they can't be listed.

    The name alone doesn't say the poller runs there. A session ended by a reboot or Ctrl+q and attached to again
    keeps its tab names, not what ran in them: tos puts a shell in the poller's tab and starts the poller from it
    (from tos 0.4.29; an older one only typed the command). The poller may have ended since, leaving the shell."""
    tabs = [t for t in list_tabs() if t["name"] in (POLLER_TAB, *OLD_POLLER_TABS)]
    panes = None
    if tabs:
        r = tos_action("list-panes", "-j", "-c", "-s", "-t")
        try:
            panes = json.loads(r.stdout) if r.returncode == 0 else None
        except ValueError:
            pass
        if panes is not None and not any("pane_command" in p for p in panes):
            panes = None  # the list doesn't say what runs in a pane
    return [(t, None if panes is None else
             [p for p in panes if not p.get("is_plugin") and p.get("tab_id") == t["tab_id"]]) for t in tabs]


def running(pane):
    """What runs in the pane now (a shell, or what was typed in it), or None when nothing does."""
    return None if pane.get("exited") or pane.get("is_held") else pane.get("pane_command")


def polling(panes):
    """Whether the poller runs in one of these panes. When they couldn't be listed, the tab's name has to do.

    The pane's command has two forms. In the tab that start opened it is what the tab was started with,
    `tos chief poll`. In a session restarted since, a shell started the poller, and the command is the one the
    process has, which `tos chief` has turned into `python3 …/chief.py poll` by then."""
    forms = (f"{SELF[-1]} poll", f"{os.path.basename(__file__)} poll")
    return panes is None or any(form in (running(p) or "") for p in panes for form in forms)


def poller_tab():
    return next((t for t, panes in poller_tabs() if polling(panes)), None)


def name_poller_tab(tab):
    """A poller started by an older tos runs in a tab named poller: the tab gets today's name, the poller runs on."""
    if tab["name"] != POLLER_TAB:
        tos_action("rename-tab-by-id", str(tab["tab_id"]), POLLER_TAB)


def retire_old_pollers(tabs):
    """Tabs with the poller's name that the poller doesn't run in (see poller_tabs), before a new one opens. One with nothing
    running in it is closed. One with a shell in it, maybe the one start was typed in, stays open without
    the name; Enter on the poller's command typed there finds the new poller running, and stops."""
    for t, panes in tabs:
        if any(running(p) for p in panes):
            tos_action("undo-rename-tab", "-t", str(t["tab_id"]))  # it follows its folder again
            print("the old poller tab had a shell in it, not the poller: it stays open, without the name")
        else:
            tos_action("close-tab-by-id", str(t["tab_id"]))
            print("closed the old poller tab: nothing was running in it")


def cmd_start(a):
    new = choose(for_start=True)
    old = started()
    if old and tos_program():  # the poller may be running there, even if you're typing somewhere else
        use(Choice(old, old == OWN_SESSION, "where start put it"))
        tab = session_running() and poller_tab()
        if tab:
            name_poller_tab(tab)
            move = ""
            if new.session != old:
                move = f" To move it to tos session '{new.session}': {CHIEF} stop, then {CHIEF} start again."
            print(f"poller is already running in tos session '{SESSION}'.{move}")
            return
    use(new)
    problem = tos_problem()
    if problem:
        die(problem)
    try:
        ensure_session()
    except RuntimeError as e:
        die(str(e))
    tabs = poller_tabs()
    # A session that has just come back starts its poller by itself, once the shell in the poller's tab is ready.
    deadline = time.monotonic() + 3
    while tabs and not any(polling(panes) for _, panes in tabs) and time.monotonic() < deadline:
        time.sleep(0.2)
        tabs = poller_tabs()
    if any(polling(panes) for _, panes in tabs):
        name_poller_tab(next(t for t, panes in tabs if polling(panes)))
        print(f"poller is already running in tos session '{SESSION}'")
    elif poller_running():
        die(f"a poller is already running, but not in a tab of tos session '{SESSION}'. Stop it, then "
            f"{CHIEF} start again")
    else:
        retire_old_pollers(tabs)
        poll_args = (["--dry-run"] if a.dry_run else []) + (["--since", a.since] if a.since else [])
        r = tos_action("new-tab", "-n", POLLER_TAB, "-c", STATE_DIR, "--", *SELF, "poll", *poll_args)
        if r.returncode != 0:
            die(f"tos new-tab failed: {r.stderr.strip()}")
        print(f"poller started in tos session '{SESSION}' ({WHY})")
    with open(STARTED_FILE, "w") as f:  # every other command works here from now on
        f.write(f"tos\n{SESSION}\n")
    if OWNED:
        print(f"attach:  tos attach {SESSION}      (detach: Ctrl-o d)")


def cmd_stop(a):
    tab = poller_tab()
    if tab is None:
        print("poller not running")
        return
    tos_action("close-tab-by-id", str(tab["tab_id"]))
    for _ in range(50):  # until it has let go of its lock, so start right after finds it gone
        if not poller_running():
            break
        time.sleep(0.1)
    if OWNED:
        print(f"poller stopped. Open Claude tabs keep running; to end everything: tos kill-session {SESSION}")
    else:
        print(f"poller stopped. Open Claude tabs keep running in your tos session '{SESSION}'.")


def cmd_check(a):
    """What chief needs, one line each, then a test notification. Exits 1 if something is missing."""
    bad = []

    def line(ok, what, detail):
        print(f"{'ok ' if ok else 'NO '} {what}: {detail}")
        if not ok:
            bad.append(what)

    v = sys.version_info
    line(v >= (3, 9), "python", f"{v.major}.{v.minor}.{v.micro} (3.9 or later)")
    line(os.path.exists(CONFIG_FILE), "settings",
         CONFIG_FILE if os.path.exists(CONFIG_FILE) else f"no {CONFIG_FILE} yet. Write it with: {CHIEF} init")
    problem = tos_problem()
    line(problem is None, "tos", problem or f"session '{SESSION}' ({WHY}); {tos_api()[1]}")
    r = subprocess.run(["gh", "auth", "token"], capture_output=True, text=True) if shutil.which("gh") else None
    if r is None or r.returncode != 0 or not r.stdout.strip():
        line(False, "gh", "not installed" if r is None else "not logged in: run gh auth login")
    else:
        try:
            line(True, "gh", f"logged in; watching for @{me()}")
        except Exception as e:  # GitHub unreachable, or a bad token
            line(False, "gh", f"can't ask GitHub who you are: {e}")
    line(bool(shutil.which("claude")), "claude", shutil.which("claude") or "not installed")
    dirs = repo_dirs()
    if not dirs:
        line(False, "REPO_DIRS", f"empty: set OWNER/REPO=PATH in {CONFIG_FILE}")
    for repo, path in dirs.items():
        line(bool(repo_dir(repo)), f"REPO_DIRS {repo}", path if repo_dir(repo) else f"{path} isn't a git clone")
    method = process_check_method()
    line(method is not None, "process check (before cleaning up a worktree)",
         {"proc": "/proc", "lsof": "lsof"}.get(method, "no /proc and no lsof: worktrees are never cleaned up"))
    if issues_dir():
        missing = [d for d in ("todo", "doing", "done") if not os.path.isdir(os.path.join(issues_dir(), d))]
        counts = ", ".join(f"{len(issue_files(d))} in {d}" for d in ("todo", "doing", "done"))
        line(not missing, "issue queue", f"{issues_dir()} ({counts})" if not missing else
             f"{issues_dir()} has no {', '.join(missing)} yet: {CHIEF} start makes them")
    cmd = desktop_notification("tos chief: test notification", "If you can see this, notifications work.")
    if shutil.which(cmd[0]):
        notify("tos chief: test notification", "If you can see this, notifications work.")
        line(True, "notifications", f"sent one with {cmd[0]}" + (f", and to ntfy.sh/{CFG['NTFY_TOPIC']}" if CFG["NTFY_TOPIC"] else ""))
    else:
        line(bool(CFG["NTFY_TOPIC"]), "notifications", f"{cmd[0]} isn't installed"
             + (f"; sent one to ntfy.sh/{CFG['NTFY_TOPIC']} only" if CFG["NTFY_TOPIC"] else ", and NTFY_TOPIC is empty"))
        if CFG["NTFY_TOPIC"]:
            notify("tos chief: test notification", "If you can see this, notifications work.")
    if bad:
        sys.exit(1)


COMMENT_URL_RE = re.compile(r"github\.com/([^/]+/[^/]+)/pull/(\d+)")


def cmd_new_job(a):
    if a.kind == "reply":
        m = COMMENT_URL_RE.search(a.target)
        if not m:
            die("usage: new-job reply <comment URL>")
        repo, n, extra = m.group(1), int(m.group(2)), [a.target]
    else:
        repo, n, extra = a.repo or default_repo(), int(a.target), []
        if not repo:
            die("pass --repo OWNER/REPO")
        if a.kind == "rereview":
            mine = my_latest_review(repo, n)
            if not mine:
                die(f"you haven't reviewed #{n} yet - use: new-job review {n}")
            pr = gh_get(f"/repos/{repo}/pulls/{n}")
            replies = author_replies(repo, n, pr["user"]["login"].lower(), parse_ts(mine["submitted_at"]))
            extra = [mine["commit_id"], "manual", *[r[1] for r in replies][-10:]]
    if not repo_dir(repo):
        die(f"no clone for {repo} in REPO_DIRS ({CONFIG_NAME})")
    pr = gh_get(f"/repos/{repo}/pulls/{n}")
    t = task(a.kind, repo, n, pr["title"], [], extra)
    if find_tab(tab_name(t)):
        die(f"tab {tab_name(t)} is already open")
    try:
        spawn(t)
    except RuntimeError as e:
        die(str(e))
    print(f"opened tab {tab_name(t)} in tos session '{SESSION}'. Attach with: tos attach {SESSION}")


def cmd_init(a):
    """Your settings file, from the example if there's none. With --from FOLDER, a prbot folder's settings and state
    come over first (chief was prbot, with everything in its own folder). Nothing already there is overwritten."""
    wrote = set()  # what this run has written: said once, as written, and not again as "already there"

    def copy(src, dst):
        if dst in wrote:
            return
        if os.path.exists(dst):
            print(f"kept   {dst} (already there)")
        elif os.path.exists(src):
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(src, dst)
            wrote.add(dst)
            print(f"wrote  {dst} (from {src})")

    if a.source:
        old = os.path.abspath(os.path.expanduser(a.source))
        if not os.path.isfile(os.path.join(old, "prbot.py")):
            die(f"{old} isn't a prbot folder: there's no prbot.py in it")
        try:  # its poller and this one would both open a tab for the same PR
            with open(os.path.join(old, "poller.lock")) as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except FileNotFoundError:
            pass
        except OSError:
            die(f"prbot's poller is still running. Stop it first: {old}/bin/stop")
        for name, dst in (("config.env", CONFIG_FILE), ("state.json", STATE_FILE), ("worktrees.json", WORKTREES_FILE)):
            copy(os.path.join(old, name), dst)
    copy(os.path.join(HERE, "config.example.env"), CONFIG_FILE)
    try:
        with open(CONFIG_FILE) as f:
            settings = f.read()
    except OSError:
        die(f"couldn't write {CONFIG_FILE}")
    if "{prbot}" in settings:
        print(f"note: a message in {CONFIG_FILE} uses {{prbot}}. Write {{chief}} threads {{n}} where it says "
              "{prbot}/bin/pr-threads {n}")
    if old_mux_setting(load_config()["MUX"]):  # prbot could open its tabs in zellij
        print(f"note: {old_mux_setting(load_config()['MUX'])}")
    # The one setting chief can't work without. Settings brought over from prbot already have it.
    has_repos = re.search(r"^[ \t]*REPO_DIRS[ \t]*=[ \t]*\S", settings, re.M)
    print(f"Your settings are in {CONFIG_FILE}. " + ("Next" if has_repos else "Set REPO_DIRS there, then") + f": {CHIEF} check")


def cmd_ls(a):
    tabs = [t["name"] for t, _ in chief_tabs()] + [t["name"] for t in list_tabs() if ISSUE_TAB_RE.match(t["name"])]
    print("open tabs:" if tabs else "no chief tabs open")
    for name in tabs:
        print(f"  {name}")
    if issues_dir():
        print(f"issues in {issues_dir()}:")
        rows = [(p, "doing", "") for p in issue_files("doing")]
        for p, what, more in issue_plan(settle=False):
            rows.append((p, "todo", f" (skipped: {more})" if what == "skip" else
                         f" (after {os.path.basename(more)})" if more != p else ""))
        for p, state, why in rows:
            title = os.path.basename(p)
            with contextlib.suppress(ChiefError, OSError):
                title = read_issue(p)[1]
            print(f"  {state:<6} {issue_tab_name(p):<28} {title[:50]}{why}")
        print(f"  done   {len(issue_files('done'))}")
    if os.path.exists(STATE_FILE):
        q = json.load(open(STATE_FILE)).get("queue", [])
        if q:
            print("waiting:")
            for t in q:
                print(f"  {tab_name(t):<10} {t['repo']}#{t['number']:<6} ({t.get('waiting', 'next poll')}) {t['title'][:50]}")


THREADS_Q = """query($o:String!,$r:String!,$n:Int!){repository(owner:$o,name:$r){pullRequest(number:$n){
 title url author{login} headRefName headRefOid
 reviews(last:30){nodes{databaseId author{login} state body submittedAt commit{oid}}}
 comments(last:60){nodes{databaseId author{login} body createdAt}}
 reviewThreads(first:100){nodes{isResolved isOutdated path line originalLine
  comments(first:30){nodes{databaseId author{login} body createdAt}}}}}}}"""


def cmd_threads(a):
    repo = a.repo or default_repo()
    if not repo:
        die("pass --repo OWNER/REPO")
    o, r = repo.split("/")
    data = gh_request("POST", "/graphql", body={"query": THREADS_Q, "variables": {"o": o, "r": r, "n": int(a.number)}})[0]
    if data.get("errors"):
        die(json.dumps(data["errors"])[:500])
    pr = data["data"]["repository"]["pullRequest"]
    who = lambda x: (x.get("author") or {}).get("login", "ghost")
    print(f"# PR #{a.number}: {pr['title']}\n{pr['url']} · @{who(pr)} · branch {pr['headRefName']} @ {pr['headRefOid'][:7]}\n")
    print("## Reviews")
    for rv in pr["reviews"]["nodes"]:
        print(f"- @{who(rv)} {rv['state']} at {rv['submittedAt']} on {(rv.get('commit') or {}).get('oid', '')[:7]} (id {rv['databaseId']})")
        if (rv.get("body") or "").strip():
            print("  " + rv["body"].strip().replace("\n", "\n  "))
    print("\n## Code threads (reply with: gh api repos/%s/pulls/%s/comments/<first comment id>/replies -f body=...)" % (repo, a.number))
    for th in pr["reviewThreads"]["nodes"]:
        status = "resolved" if th["isResolved"] else "OPEN"
        status += ", outdated" if th["isOutdated"] else ""
        print(f"\n### [{status}] {th['path']}:{th.get('line') or th.get('originalLine')}")
        for c in th["comments"]["nodes"]:
            print(f"- @{who(c)} at {c['createdAt']} (id {c['databaseId']}):\n  " + (c.get("body") or "").strip().replace("\n", "\n  "))
    print("\n## Conversation")
    for c in pr["comments"]["nodes"]:
        print(f"- @{who(c)} at {c['createdAt']} (id {c['databaseId']}):\n  " + (c.get("body") or "").strip().replace("\n", "\n  "))


def rereview_intro(n, extra):
    """First sentence of a rerev message: why the tab opened."""
    reason = extra[1] if len(extra) > 1 else "manual"
    links = " ".join(u for u in extra[2:] if u.startswith("https://github.com/"))
    if "request" in reason and links:
        return f"My review was re-requested on PR #{n}, and the author replied: {links}."
    if "request" in reason:
        return f"My review was re-requested on PR #{n}."
    if links:
        return f"The author replied to my review on PR #{n}: {links}."
    return f"Re-check my review on PR #{n}."


def message_template(kind):
    """The message for a kind of tab: from chief.env (MESSAGE_REVIEW, ...) if it's set there, else chief's own."""
    return CFG.get(f"MESSAGE_{kind.upper()}") or MESSAGES[kind]


def first_message(kind, fields):
    """The first message for a tab: its template filled in, then the close-the-tab sentence."""
    template = message_template(kind)
    try:
        names = {f for _, f, _, _ in string.Formatter().parse(template) if f is not None}
        unknown = sorted(names - set(PLACEHOLDERS))
        if unknown:
            raise KeyError(unknown[0])
        text = template.format(**{**dict.fromkeys(PLACEHOLDERS, ""), **fields})
    except (KeyError, IndexError, ValueError) as e:
        where = f"MESSAGE_{kind.upper()} in {CONFIG_NAME}" if CFG.get(f"MESSAGE_{kind.upper()}") else "its message"
        known = ", ".join("{%s}" % k for k in PLACEHOLDERS)
        raise ChiefError(f"{where} can't be filled in ({e!r}). Placeholders: {known}; write {{{{ and }}}} for braces")
    return text + DONE_CLAUSE.format(chief=CHIEF)


def pause(msg):
    try:
        input(f"{msg} - press Enter to close this tab. ")
    except EOFError:
        pass


def start_claude(name, cwd, msg, issue=False, resume=None):
    """Inside a tab: runs Claude in `cwd` with its first message, then closes the tab.

    An issue's tab starts it as `tos claude`, for the docs pane and tos's added instructions, and lets it read and
    write the issue queue's folder, where its issue file is.

    `resume` is the id of a conversation to go back to, after the session was restarted. The message was sent in
    it already, so it isn't sent again."""
    try:
        if not os.get_terminal_size().columns:
            raise OSError
    except OSError:  # a tab opened while nobody is attached can start at 0x0
        subprocess.run(["stty", "cols", "160", "rows", "48"], capture_output=True)
    mode = CFG["PERMISSION_MODE"] if CFG["PERMISSION_MODE"] in SAFE_MODES else "manual"
    program = [tos_program() or "tos", "claude"] if issue else ["claude"]
    args = [*program, "--settings", settings_file(issue), "--permission-mode", mode]
    if issue and issues_dir():
        args += ["--add-dir", issues_dir()]  # takes a list: an option must follow it, never the message
    if CFG["CLAUDE_MODEL"]:
        args += ["--model", CFG["CLAUDE_MODEL"]]
    if CFG["CLAUDE_EFFORT"] in ("low", "medium", "high", "xhigh", "max"):
        args += ["--effort", CFG["CLAUDE_EFFORT"]]  # this session only; your default elsewhere is unchanged
    # -n last: options that take lists would swallow the message
    args += ["-n", name, *(["--resume", resume] if resume else [msg])]
    env = clean_env()
    env["TOS_CHIEF_TAB"] = name
    try:
        rc = subprocess.run(args, cwd=cwd, env=env).returncode
    except OSError as e:
        rc = None
        pause(f"tos chief: couldn't start {args[0]}: {e}")
    if rc:
        pause(f"claude exited with code {rc}")
    tab = own_tab_id()
    if tab is not None:
        tos_action("close-tab-by-id", str(tab))


def cmd_run_issue(a):
    """Inside an issue's tab: start Claude in the issue's folder, told which file to solve."""
    path = os.path.abspath(a.file)
    try:
        folder, title = read_issue(path)
        msg = first_message("issue", dict(file=path, title=title, chief=CHIEF))
    except (ChiefError, OSError) as e:
        return pause(f"tos chief: {os.path.basename(path)}: {e}")
    start_claude(issue_tab_name(path), folder, msg, issue=True, resume=a.resume)


def cmd_run(a):
    """Inside a tab: start Claude in your clone with a one-line instruction, then close the tab."""
    if a.kind not in KINDS or not re.match(r"^[\w.-]+/[\w.-]+$", a.repo) or not a.number.isdigit():
        return pause("tos chief: bad arguments")
    cwd = repo_dir(a.repo)
    if not cwd:
        return pause(f"tos chief: no clone for {a.repo} in REPO_DIRS")
    n = int(a.number)
    name = f"{KINDS[a.kind]}-{n}"
    note = ""
    if a.kind == "fix":  # your own PR: work in its branch's worktree (found or created)
        try:
            cwd, note = prepare_fix_worktree(a.repo, n)
        except (ChiefError, GHError) as e:
            return pause(f"tos chief: {e}")
    fields = dict(n=n, chief=CHIEF, sha=(a.extra[0][:12] if a.extra else ""), url=(a.extra[0] if a.extra else ""),
                  note=note, intro=rereview_intro(n, a.extra))
    try:
        msg = first_message(a.kind, fields)
    except ChiefError as e:
        return pause(f"tos chief: {e}")
    start_claude(name, cwd, msg)


CLOSING = os.path.join(CACHE, "closing")


def closing_mark():
    pane = os.environ.get(PANE_VAR, "")
    return os.path.join(CLOSING, re.sub(r"\D", "", pane) or "none")


def cmd_done(a):
    """Run by Claude once you've decided: mark the tab, then close it after a grace period."""
    tab, name = own_tab_id(), os.environ.get("TOS_CHIEF_TAB", "")
    if tab is None or not is_chief_tab(name):
        die("not inside a chief tab, so there's nothing to close")
    os.makedirs(CLOSING, exist_ok=True)
    mark = closing_mark()
    open(mark, "w").close()
    tos_action("rename-tab-by-id", str(tab), "✓ " + name)
    secs = max(0, int(CFG["CLOSE_GRACE_SECS"]))
    # The session goes along explicitly: the closer must act on the session this tab is in, nothing else.
    subprocess.Popen([*SELF, "close-later", SESSION, str(tab), mark, name, str(secs)],
                     stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                     start_new_session=True, close_fds=True)
    print(f"Closing this tab in {secs}s. Type anything to keep it open.")


def cmd_close_later(a):
    time.sleep(int(a.secs))
    if os.path.exists(a.mark):
        os.remove(a.mark)
        tos_action("close-tab-by-id", a.tab, session=a.session)
    else:  # you typed something during the grace period
        tos_action("rename-tab-by-id", a.tab, a.name, session=a.session)


def cmd_cleanup(a):
    """By hand: every worktree in your clones whose branch's PR has merged (not only ones fix tabs used)."""
    for repo, clone in repo_dirs().items():
        if not repo_dir(repo):
            continue
        default = default_branch(clone)
        for w in list_worktrees(clone):
            branch = w.get("branch")
            if not branch or same_path(w["path"], clone) or branch in ("main", "master", default):
                continue
            label = f"{w['path']}  [{branch}]"
            action, pr, why = cleanup_decision(repo, branch, w["path"])
            prn = f"PR #{pr['number']}" if pr else "no PR"
            if action != "remove":
                print(f"keep     {label}: {why}" + (f" ({prn})" if pr and action == "keep" else ""))
            elif a.dry_run:
                print(f"remove   {label}: {prn} merged  (dry run: nothing done)")
            else:
                remove_worktree(repo, branch, w["path"])
                with worktree_records() as recs:
                    recs.pop(f"{repo}:{branch}", None)
                print(f"removed  {label}: {prn} merged; worktree and local branch deleted")
                log(f"cleanup: removed {w['path']} and branch {branch} ({prn} merged)")


# ---------------------------------------------------------------- the tabs where issues are written

# `tos claude` started in the queue's folder writes your tasks into todo/. Once such a Claude has written an issue
# and you've left it alone for ISSUE_CLEAR_SECS, its tab clears itself, or closes if another one is fresh already:
# started or cleared, with no message sent since. `tos claude` adds the hook `tos chief hook queue` there
# (crates/tos/src/agents.rs), and what it has seen of each tab's conversation is kept in one file.
# Plan: docs/plans/2026-12-30-clear-issue-writing-tabs.md.
WRITERS_FILE = os.path.join(CACHE, "issue-writers.json")
WRITER_SETTINGS = "claude/settings-issues.json"  # in the command line of a Claude that `tos claude` started there
SCREEN_TRIES = 3  # looks in a row that find no input box before it counts as you being in a menu
WAKE_SECS = 600  # how much longer to wait for a Claude that went on by itself, such as after a background command


@contextlib.contextmanager
def file_lock(name):
    os.makedirs(CACHE, exist_ok=True)
    with open(os.path.join(CACHE, name), "w") as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        yield


@contextlib.contextmanager
def writers():
    """What the hooks know of each conversation, by "session:pane", to read and change. Held only for a moment:
    the hooks wait for it. For each one:
      fresh    started or cleared, and no message sent since
      known    the queue's files when you last sent a message: any other is new
      created  the issues this conversation has written
      wrote    whether the reply being written has written or changed one of those
      pending  the wait that will clear or close the tab, or None"""
    with file_lock("issue-writers.lock"):
        try:
            with open(WRITERS_FILE) as f:
                all_ = json.load(f)
        except (OSError, ValueError):
            all_ = {}
        before = json.dumps(all_)
        yield all_
        if json.dumps(all_) != before:
            tmp = f"{WRITERS_FILE}.tmp"
            with open(tmp, "w") as f:
                json.dump(all_, f)
            os.replace(tmp, WRITERS_FILE)


def queue_paths():
    """Every issue file, by name. The poller moves a new one out of todo within seconds, so all three folders."""
    return {os.path.basename(p): p for state in ("done", "doing", "todo") for p in issue_files(state)}


def issues_written(payload, known, created):
    """The names of the issues a tool call wrote: new ones, and ones in `created` that it changed. A file named by
    its path counts when it's in the queue. For a shell command, the file must have changed while the command ran,
    and the command must name it, with or without the date in front, which is often `$(date ...)` there."""
    call = payload.get("tool_input") or {}
    paths = queue_paths()
    named = call.get("file_path")
    if named:
        folder, name = os.path.split(os.path.realpath(os.path.join(payload.get("cwd") or "", named)))
        in_queue = os.path.dirname(folder) == os.path.realpath(issues_dir())
        return [name] if in_queue and name in paths and (name not in known or name in created) else []
    command = call.get("command") or ""
    began = time.time() - (payload.get("duration_ms") or 10_000) / 1000 - 1
    out = []
    for name, path in paths.items():
        if name in known and name not in created:
            continue
        if re.sub(r"^\d{4}-\d\d-\d\d-\d{4}-", "", name) not in command:
            continue
        try:
            if os.path.getmtime(path) >= began:  # moving a file, as the poller does, leaves this time as it was
                out.append(name)
        except OSError:
            pass
    return out


def writer_hook(payload):
    """Claude Code's hook in a tab where issues are written. Prints nothing: output becomes context."""
    session, pane = pane_session(), os.environ.get(PANE_VAR)
    if not session or not issues_dir():
        return
    event, key, wait = payload.get("hook_event_name"), f"{session}:{pane}", None
    if event == "SessionStart" and payload.get("source") == "compact":
        return  # the same conversation, shorter
    with writers() as all_:
        w = all_.get(key)
        if event == "SessionStart":
            all_[key] = dict(fresh=payload.get("source") in ("startup", "clear"), known=sorted(queue_paths()),
                             created=[], wrote=False, pending=None)
        elif event == "UserPromptSubmit":
            if w is None:
                w = all_[key] = dict(created=[], wrote=False)
            w.update(fresh=False, known=sorted(queue_paths()), pending=None)
        elif w is None:
            return
        elif event == "PostToolUse":
            names = issues_written(payload, w["known"], w["created"])
            w["created"] = sorted({*w["created"], *names})
            # Still pending: Claude went on by itself, with no message from you. The wait starts again after it.
            w["wrote"] = bool(w["wrote"] or names or w["pending"])
            w["pending"] = None
        elif event == "Stop":
            if w["wrote"] or w["pending"]:
                wait = w["pending"] = str(time.time_ns())
            w["wrote"] = False
    if wait:
        subprocess.Popen([*SELF, "clear-later", session, pane, wait], stdin=subprocess.DEVNULL,
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True, close_fds=True)


SGR_RE = re.compile(r"\x1b\[([0-9;:]*)m")


def typed_text(line):
    """A screen line's text without what is drawn dim, which is how Claude Code shows a suggestion."""
    out, dim, at = [], False, 0
    for m in [*SGR_RE.finditer(line), None]:
        if not dim:
            out.append(line[at:m.start() if m else len(line)])
        if m is None:
            break
        at, codes = m.end(), re.split("[;:]", m.group(1) or "0")
        i = 0
        while i < len(codes):
            code = codes[i]
            if code in ("38", "48", "58"):  # a colour: the numbers after it aren't styles
                i += 4 if codes[i + 1:i + 2] == ["2"] else 2
            elif code in ("", "0", "22"):
                dim = False
            elif code == "2":
                dim = True
            i += 1
    return "".join(out)


def input_box(screen):
    """What is typed in Claude Code's input box, and whether Claude is working, from the pane's screen with its
    styles. The box is the last thing between two lines, and starts with ❯. The text is None when there's no such
    box: a menu or a question is in its place, or `!` began a shell command."""
    lines = screen.splitlines()
    plain = [SGR_RE.sub("", line) for line in lines]
    rules = [i for i, line in enumerate(plain) if line.strip().startswith("───")]
    working = any("to interrupt" in line for line in plain[rules[-1] + 1:]) if rules else False
    if len(rules) < 2 or not plain[rules[-2] + 1].startswith("❯"):
        return None, working
    typed = "\n".join(typed_text(line) for line in lines[rules[-2] + 1:rules[-1]])
    return typed.replace("❯", "", 1).strip(), working


def look(session, pane):
    r = tos_action("dump-screen", "-p", pane, "--ansi", session=session)
    return input_box(r.stdout) if r.returncode == 0 else (None, False)


def is_pending(key, wait):
    with writers() as all_:
        return (all_.get(key) or {}).get("pending") == wait


def left_alone(session, pane, wait, secs):
    """Waits `secs`. True if you typed nothing in the pane, sent or not, and Claude is idle."""
    start, unread = time.monotonic(), 0
    while is_pending(f"{session}:{pane}", wait):
        time.sleep(1)
        waited = time.monotonic() - start
        typed, working = look(session, pane)
        if typed or waited > secs + WAKE_SECS:
            return False
        unread = unread + 1 if typed is None else 0
        if unread == SCREEN_TRIES:
            return False
        if waited >= secs and typed == "" and not working:
            return is_pending(f"{session}:{pane}", wait)
    return False


def runs_writer(pane):
    """Whether a Claude started with `tos claude` in the queue's folder is still in the pane. tos gives the program
    in the foreground, except for a tab opened with a command: there it gives that command, and the tab closes when
    it ends."""
    return (WRITER_SETTINGS in (pane.get("pane_command") or "")
            or bool(re.match(r"(\S*/)?tos claude( |$)", pane.get("terminal_command") or "")))


def fresh_writer(session, pane, panes):
    """Whether another tab of the session where issues are written is fresh, with nothing typed in it."""
    live = {str(p["id"]) for p in panes if runs_writer(p)}
    with writers() as all_:
        for key in [k for k in all_ if k.rpartition(":")[0] == session]:
            if key.rpartition(":")[2] not in live:
                del all_[key]  # its Claude has exited
        fresh = [k.rpartition(":")[2] for k, w in all_.items() if k.rpartition(":")[0] == session and w["fresh"]]
    return any(p != pane and look(session, p) == ("", False) for p in fresh)


def clear_writer(session, pane):
    """Types /clear, and waits until Claude has cleared the conversation. Enter goes separately: sent with the text,
    it was once lost (docs/findings/2026-12-30-clear-issue-writing-tabs.md). It goes only if /clear is all there is."""
    tos_action("write-chars", "-p", pane, "/clear", session=session)
    for _ in range(3):
        time.sleep(0.5)
        if look(session, pane)[0] != "/clear":
            break
        tos_action("send-keys", "-p", pane, "Enter", session=session)
        for _ in range(20):
            time.sleep(0.25)
            with writers() as all_:
                if (all_.get(f"{session}:{pane}") or {}).get("fresh"):
                    return True
    return False


def cmd_clear_later(a):
    """After a reply that wrote an issue: waits, then clears the tab, or closes it if another is fresh."""
    try:
        secs = max(0, int(CFG["ISSUE_CLEAR_SECS"]))
    except ValueError:
        secs = 60
    if not left_alone(a.session, a.pane, a.wait, secs):
        return
    # One tab at a time, until it is cleared or closed: of two that finish together, the second finds the first fresh.
    with file_lock("issue-writers-clear.lock"):
        try:
            panes = json.loads(tos_action("list-panes", "-j", session=a.session).stdout)
        except ValueError:
            return
        mine = next((p for p in panes if str(p["id"]) == a.pane), None)
        if mine is None or not runs_writer(mine):
            return  # Claude has exited: /clear would go to your shell
        # A tab you've split keeps what you have beside Claude (the docs pane isn't yours): it's cleared instead.
        alone = all(p["id"] == mine["id"] or p.get("kind") == "docs" for p in panes if p["tab_id"] == mine["tab_id"])
        close = alone and fresh_writer(a.session, a.pane, panes)
        # Another tab may have taken its time with the lock: look at this one again, last.
        if look(a.session, a.pane) != ("", False) or not is_pending(f"{a.session}:{a.pane}", a.wait):
            return
        where = f"tab {mine['tab_id']} in session '{a.session}'"
        if close:
            tos_action("close-tab-by-id", str(mine["tab_id"]), session=a.session)
            log(f"issue written: closed {where} (another is fresh)")
        elif clear_writer(a.session, a.pane):
            log(f"issue written: cleared {where}")
        else:
            log(f"issue written: couldn't clear {where}")


def cmd_hook(a):
    name = os.environ.get("TOS_CHIEF_TAB", "")
    try:
        payload = json.load(sys.stdin)
    except ValueError:
        payload = {}
    if a.event == "queue":
        return writer_hook(payload)
    if not is_chief_tab(name):
        return
    if a.event == "prompt":  # you sent a message: cancel a pending close (prints nothing: output becomes context)
        try:
            os.remove(closing_mark())
        except OSError:
            pass
        return
    if a.event == "notification":
        notify(f"tos chief: {name} needs you", payload.get("message", ""))
        return
    if os.path.exists(closing_mark()):
        return  # closing: keep the ✓ name
    # stop: the first time Claude finishes in this session, mark the tab and tell you
    marks = os.path.join(CACHE, "notified")
    os.makedirs(marks, exist_ok=True)
    sid = re.sub(r"[^\w-]", "", str(payload.get("session_id", name)))
    mark = os.path.join(marks, sid)
    if os.path.exists(mark):
        return
    open(mark, "w").close()
    for f in os.listdir(marks):
        p = os.path.join(marks, f)
        if time.time() - os.path.getmtime(p) > 7 * 86400:
            os.remove(p)
    tab = own_tab_id()  # hooks run inside Claude, which runs inside the tab's pane
    if tab is not None:
        tos_action("rename-tab-by-id", str(tab), "* " + name)
    notify(f"tos chief: {name} is ready for you")


# Where chief works: decided here, once everything it needs is defined.
use(choose())


def main():
    p = argparse.ArgumentParser(prog="tos chief", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("init"); s.set_defaults(fn=cmd_init); s.add_argument("--from", dest="source")
    s = sub.add_parser("start"); s.set_defaults(fn=cmd_start)  # its options are passed on to poll
    s.add_argument("--dry-run", action="store_true"); s.add_argument("--since")
    s = sub.add_parser("stop"); s.set_defaults(fn=cmd_stop)
    s = sub.add_parser("check"); s.set_defaults(fn=cmd_check)
    s = sub.add_parser("poll"); s.set_defaults(fn=cmd_poll)
    s.add_argument("--dry-run", action="store_true"); s.add_argument("--once", action="store_true"); s.add_argument("--since")
    s = sub.add_parser("new-job"); s.set_defaults(fn=cmd_new_job)
    s.add_argument("kind", choices=list(KINDS)); s.add_argument("target"); s.add_argument("--repo")
    s = sub.add_parser("ls"); s.set_defaults(fn=cmd_ls)
    s = sub.add_parser("threads"); s.set_defaults(fn=cmd_threads); s.add_argument("number"); s.add_argument("--repo")
    s = sub.add_parser("cleanup"); s.set_defaults(fn=cmd_cleanup); s.add_argument("--dry-run", action="store_true")
    s = sub.add_parser("run"); s.set_defaults(fn=cmd_run)
    s.add_argument("kind"); s.add_argument("repo"); s.add_argument("number"); s.add_argument("extra", nargs="*")
    s = sub.add_parser("run-issue"); s.set_defaults(fn=cmd_run_issue); s.add_argument("file")
    s.add_argument("--resume")  # typed by a restored session: crates/tos/src/chief.rs
    s = sub.add_parser("hook"); s.set_defaults(fn=cmd_hook); s.add_argument("event", choices=["stop", "notification", "prompt", "queue"])
    s = sub.add_parser("done"); s.set_defaults(fn=cmd_done)
    s = sub.add_parser("close-later"); s.set_defaults(fn=cmd_close_later)
    for arg in ("session", "tab", "mark", "name", "secs"):
        s.add_argument(arg)
    s = sub.add_parser("clear-later"); s.set_defaults(fn=cmd_clear_later)
    for arg in ("session", "pane", "wait"):
        s.add_argument(arg)
    a = p.parse_args()
    a.fn(a)


if __name__ == "__main__":
    main()
