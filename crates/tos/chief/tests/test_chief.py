"""Tests for tos chief (crates/tos/chief/chief.py). Run them from the repository's top folder:

    python3 -m unittest discover -s crates/tos/chief/tests -v

They work on a copy of chief.py in a temporary folder, with its own chief.env beside it (how it runs without
`tos chief`), so they never touch yours, your state or your sessions. For the whole run tos is pointed at a
throwaway socket folder and a throwaway HOME, and the variables that `tos chief` and its tabs set are removed, so
the tests also pass in a tab that chief opened. The session tests start throwaway tos sessions, and are skipped
when tos isn't installed. Nothing reaches GitHub, and a stub stands in for Claude.
"""
import argparse
import contextlib
import importlib.util
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import types
import unittest

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The variables a tos pane has. SESSION=auto reads them, and these tests may themselves run inside a pane, so
# they're cleared for the whole run. A test that wants them sets them.
PANE_VARS = ("TOS_PANE_ID", "TOS_SESSION")
# What `tos chief` tells chief.py (the tos that runs it, your settings file, the state folder), and what a tab
# chief opened has (its name). chief.py reads them before anything beside it, so a test that inherited them, as in
# a tab chief opened for an issue, would read your real settings and write to your real state. Cleared for the
# whole run; StartedByTos sets its own.
CHIEF_VARS = ("TOS_CHIEF_TOS", "TOS_CHIEF_CONFIG", "TOS_CHIEF_STATE", "TOS_CHIEF_TAB")
_saved = {}


def setUpModule():
    """Clears the pane's variables and chief's own, and points tos at throwaway folders, so no test can see or
    change your settings, your state or your sessions. Socket paths must stay short, so they go straight under
    /tmp."""
    home = tempfile.mkdtemp()
    isolated = {"HOME": home, "TOS_STATE_DIR": os.path.join(home, "tos-state"),
                "TOS_SOCKET_DIR": f"/tmp/chf-{os.getpid()}-t"}
    for k in (*PANE_VARS, *CHIEF_VARS, *isolated):
        _saved[k] = os.environ.get(k)
        os.environ.pop(k, None)
    os.environ.update(isolated)


def tearDownModule():
    for k in ("HOME", "TOS_SOCKET_DIR"):
        shutil.rmtree(os.environ[k], True)
    for k, v in _saved.items():
        restore_env(k, v)


def pane_of(name, session="outer"):
    """The variables a pane of `name` has, in `session`: tos, or zellij, whose panes chief takes no notice of."""
    return {"tos": {"TOS_PANE_ID": "3", "TOS_SESSION": session},
            "zellij": {"ZELLIJ_PANE_ID": "3", "ZELLIJ_SESSION_NAME": session, "ZELLIJ": "0"}}[name]


def make_copy(tmp, config):
    """A copy of chief in tmp/chief, with `config` as its chief.env. Returns its folder."""
    root = os.path.join(tmp, "chief")
    os.makedirs(root)
    for name in ("chief.py", "config.example.env", "issues-CLAUDE.md"):
        shutil.copy(os.path.join(REPO, name), root)
    write_config(root, config)
    return root


def write_config(root, config):
    with open(os.path.join(root, "chief.env"), "w") as f:
        f.write("".join(f"{k}={v}\n" for k, v in config.items()))


def load(root):
    """The copy's chief.py as a new module. It reads its chief.env as it's imported."""
    spec = importlib.util.spec_from_file_location(f"chief_{len(sys.modules)}", os.path.join(root, "chief.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def wait_for(check, secs=10.0):
    end = time.time() + secs
    while time.time() < end:
        result = check()
        if result:
            return result
        time.sleep(0.1)
    return check()


class Config(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)

    def module(self, **config):
        return load(make_copy(self.tmp, config))

    def test_defaults(self):
        m = self.module()
        self.assertEqual((m.SESSION_SETTING, m.SESSION), ("auto", "chief"))

    def test_the_old_name_of_the_session_setting(self):
        self.assertEqual(self.module(ZELLIJ_SESSION="old").SESSION, "old")
        shutil.rmtree(os.path.join(self.tmp, "chief"))
        self.assertEqual(self.module(SESSION="new", ZELLIJ_SESSION="old").SESSION, "new")

    def test_an_old_mux_line_that_means_tos_is_ignored(self):
        """Until tos 0.4.22 MUX chose between tos and zellij. A settings file may still have the line."""
        for value in ("auto", "tos", "TOS", ""):
            m = self.module(MUX=value, SESSION="work")
            self.assertEqual((m.SESSION, m.WHY), ("work", "SESSION=work in chief.env"), value)
            shutil.rmtree(os.path.join(self.tmp, "chief"))

    def test_an_old_mux_line_for_zellij_stops_with_a_message(self):
        root = make_copy(self.tmp, {"MUX": "zellij"})
        r = subprocess.run([sys.executable, os.path.join(root, "chief.py"), "ls"], capture_output=True, text=True)
        self.assertEqual(r.returncode, 1)
        self.assertIn("tos chief: MUX=zellij in chief.env, but chief only opens its tabs in tos now. Remove that "
                      f"line from {os.path.join(root, 'chief.env')}", r.stderr)

    def test_one_pair_of_quotes_is_removed(self):
        m = self.module(MESSAGE_REVIEW='"Review #{n} "carefully""', CLAUDE_MODEL="it's")
        self.assertEqual(m.CFG["MESSAGE_REVIEW"], 'Review #{n} "carefully"')
        self.assertEqual(m.CFG["CLAUDE_MODEL"], "it's")


class Messages(unittest.TestCase):
    FIELDS = dict(n=487, chief="/p", sha="abc", url="https://x", note="", intro="Hi.")

    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)

    def module(self, **config):
        return load(make_copy(self.tmp, config))

    def test_the_default_message_and_the_close_sentence(self):
        m = self.module()
        msg = m.first_message("review", self.FIELDS)
        self.assertTrue(msg.startswith("Review PR #487. "), msg)
        self.assertIn(f'When I say "close the tab", run {m.CHIEF} done after', msg)

    def test_config_replaces_a_message_but_not_the_close_sentence(self):
        m = self.module(MESSAGE_REVIEW="Look at #{n} with {{care}}.")
        msg = m.first_message("review", self.FIELDS)
        self.assertTrue(msg.startswith("Look at #487 with {care}. When I say \"close the tab\""), msg)
        self.assertTrue(m.first_message("fix", self.FIELDS).startswith("Address the reviewers' comments"))

    def test_the_example_config_shows_each_default_message(self):
        m = self.module()
        with open(os.path.join(REPO, "config.example.env")) as f:
            example = f.read()
        for kind, msg in m.MESSAGES.items():
            self.assertIn(f"# {msg}\nMESSAGE_{kind.upper()}=\n", example, kind)

    def test_an_unknown_placeholder_is_explained(self):
        m = self.module(MESSAGE_FIX="Fix {number}")
        with self.assertRaises(m.ChiefError) as e:
            m.first_message("fix", self.FIELDS)
        self.assertIn("MESSAGE_FIX in chief.env", str(e.exception))
        self.assertIn("{n}", str(e.exception))

    def test_an_unclosed_brace_is_explained(self):
        m = self.module(MESSAGE_FIX="Fix {n")
        with self.assertRaises(m.ChiefError):
            m.first_message("fix", self.FIELDS)


class Notifications(unittest.TestCase):
    def test_macos_uses_osascript_with_the_texts_as_arguments(self):
        tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, tmp, True)
        m = load(make_copy(tmp, {}))
        platform = sys.platform
        try:
            sys.platform = "darwin"
            cmd = m.desktop_notification('a "quoted" title', "body")
        finally:
            sys.platform = platform
        self.assertEqual(cmd[0], "osascript")
        self.assertEqual(cmd[-2:], ['a "quoted" title', "body"])
        self.assertNotIn("quoted", " ".join(cmd[1:-2]))
        self.assertEqual(m.desktop_notification("t", "b")[:1], ["notify-send"] if platform != "darwin" else ["osascript"])


class ProcessCheck(unittest.TestCase):
    """The check before cleanup removes a worktree: is anything running inside it?"""

    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.m = load(make_copy(self.tmp, {}))
        self.inside = os.path.join(self.tmp, "worktree", "sub")
        self.outside = os.path.join(self.tmp, "elsewhere")
        os.makedirs(self.inside)
        os.makedirs(self.outside)
        self.proc = subprocess.Popen(["sleep", "60"], cwd=self.inside)
        self.addCleanup(self.proc.wait)
        self.addCleanup(self.proc.kill)

    def check(self, method):
        self.assertIs(self.m.processes_inside(os.path.join(self.tmp, "worktree"), method), True)
        self.assertIs(self.m.processes_inside(self.outside, method), False)

    @unittest.skipUnless(os.path.isdir("/proc/self"), "no /proc")
    def test_proc(self):
        self.check("proc")

    @unittest.skipUnless(shutil.which("lsof"), "lsof isn't installed")
    def test_lsof(self):
        self.check("lsof")

    def test_no_way_to_tell(self):
        self.assertIsNone(self.m.processes_inside(self.outside, "none"))


class TosVersion(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.bin = os.path.join(self.tmp, "fakebin")
        os.makedirs(self.bin)
        path = os.environ["PATH"]
        os.environ["PATH"] = self.bin + os.pathsep + path
        self.addCleanup(os.environ.__setitem__, "PATH", path)
        self.m = load(make_copy(self.tmp, {}))

    def fake_tos(self, version):
        with open(os.path.join(self.bin, "tos"), "w") as f:
            f.write(f"#!/bin/sh\necho '{version}'\n")
        os.chmod(os.path.join(self.bin, "tos"), 0o755)

    def test_api_2_is_enough(self):
        self.fake_tos("tos 0.3.1 (extension API 2)")
        self.assertIsNone(self.m.tos_problem())

    def test_older_tos_says_to_update(self):
        self.fake_tos("tb 0.1.1 (extension API 1)")
        self.assertIn("Run: tos update", self.m.tos_problem())


class Where(unittest.TestCase):
    """SESSION=auto: the tos session chief works in, and how it says it chose. tos is a stand-in that writes down its
    arguments and lists no session."""

    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)

    def module(self, panes=(), started=None, **config):
        self.bin = tempfile.mkdtemp(dir=self.tmp)
        with open(os.path.join(self.bin, "tos"), "w") as f:
            f.write(f'#!/bin/sh\necho "$@" >> "{self.bin}/tos.log"\nexit 0\n')
        os.chmod(os.path.join(self.bin, "tos"), 0o755)
        self.root = make_copy(tempfile.mkdtemp(dir=self.tmp), dict({"SESSION": "auto"}, **config))
        if started:
            with open(os.path.join(self.root, "started"), "w") as f:
                f.write(started)
        self.env = {"PATH": self.bin}
        for name in panes:
            self.env.update(pane_of(name))
        with env_set(self.env):
            return load(self.root)

    def where(self, m):
        return m.SESSION, m.OWNED, m.WHY

    def test_your_pane_gives_the_session(self):
        self.assertEqual(self.where(self.module(panes=["tos"])), ("outer", False, "you're in it"))

    def test_outside_any_session_chiefs_own(self):
        expected = ("chief", True, "outside any session, so chief's own")
        self.assertEqual(self.where(self.module()), expected)
        # A zellij pane is outside any tos session.
        self.assertEqual(self.where(self.module(panes=["zellij"])), expected)

    def test_where_start_put_it_beats_the_pane(self):
        m = self.module(panes=["tos"], started="tos\nmain\n")
        self.assertEqual(self.where(m), ("main", False, "where start put it"))
        # A file from before sessions were remembered: chief's own session.
        m = self.module(started="tos\n")
        self.assertEqual(self.where(m), ("chief", True, "where start put it"))
        # A file from when chief could put the poller in zellij says nothing about tos: the pane decides.
        m = self.module(panes=["tos"], started="zellij\nmain\n")
        self.assertEqual(self.where(m), ("outer", False, "you're in it"))

    def test_the_setting_always_wins(self):
        m = self.module(SESSION="work", panes=["tos"], started="tos\nmain\n")
        self.assertEqual(self.where(m), ("work", True, "SESSION=work in chief.env"))

    def test_your_session_is_never_started_or_deleted(self):
        m = self.module(started="tos\nmain\n")  # main isn't running: the stand-in lists nothing
        with env_set(self.env):
            with self.assertRaises(RuntimeError) as e:
                m.ensure_session()
        self.assertIn("chief doesn't start or delete your own sessions", str(e.exception))
        with open(os.path.join(self.bin, "tos.log")) as f:
            self.assertEqual(set(f.read().split()), {"list-sessions", "-n"})


def env_set(values):
    """Sets these environment variables for a `with` block."""
    import contextlib

    @contextlib.contextmanager
    def block():
        saved = {k: os.environ.get(k) for k in values}
        os.environ.update(values)
        try:
            yield
        finally:
            for k, v in saved.items():
                restore_env(k, v)
    return block()


class Check(unittest.TestCase):
    """`tos chief check`, with stand-ins for gh, tos, claude and the notification program."""

    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.bin = os.path.join(self.tmp, "fakebin")
        os.makedirs(self.bin)
        self.sent = os.path.join(self.tmp, "notified")
        notifier = "osascript" if sys.platform == "darwin" else "notify-send"
        for name, body in (("gh", "echo fake-token"), ("tos", "echo 'tos 0.3.1 (extension API 2)'"),
                           ("claude", "true"), (notifier, f'echo "$@" > "{self.sent}"')):
            self.fake(name, body)
        clone = os.path.join(self.tmp, "widgets")
        os.makedirs(os.path.join(clone, ".git"))
        self.root = make_copy(self.tmp, {"GH_USER": "tester", "REPO_DIRS": f"acme/widgets={clone},acme/gone=/nowhere"})

    def fake(self, name, body):
        with open(os.path.join(self.bin, name), "w") as f:
            f.write(f"#!/bin/sh\n{body}\n")
        os.chmod(os.path.join(self.bin, name), 0o755)

    def check(self):
        env = dict(os.environ, PATH=self.bin + os.pathsep + "/usr/bin:/bin")
        return subprocess.run([sys.executable, os.path.join(self.root, "chief.py"), "check"], capture_output=True,
                              text=True, env=env)

    def test_it_says_what_works_and_what_doesnt(self):
        r = self.check()
        self.assertEqual(r.returncode, 1, r.stdout)  # acme/gone has no clone
        out = r.stdout
        self.assertIn("ok  tos: session 'chief' (outside any session, so chief's own); tos 0.3.1 (extension API 2)\n",
                      out)
        self.assertIn("ok  gh: logged in; watching for @tester", out)
        self.assertIn("ok  REPO_DIRS acme/widgets:", out)
        self.assertIn("NO  REPO_DIRS acme/gone: /nowhere isn't a git clone", out)
        self.assertIn("ok  notifications: sent one with", out)
        with open(self.sent) as f:
            self.assertIn("tos chief: test notification", f.read())

    def test_an_old_tos_and_no_claude(self):
        self.fake("tos", "echo 'tb 0.1.1 (extension API 1)'")
        os.remove(os.path.join(self.bin, "claude"))
        out = self.check().stdout
        self.assertIn("NO  tos: chief needs tos with extension API 2 or later", out)
        if not shutil.which("claude", path="/usr/bin:/bin"):  # a system-wide claude would be found anyway
            self.assertIn("NO  claude: not installed", out)


class StartedByTos(unittest.TestCase):
    """How `tos chief` runs it: from tos's data folder, told where tos, your settings and the state are."""

    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)
        root = make_copy(self.tmp, {"SESSION": "beside"})  # beside the script: not read
        config = os.path.join(self.tmp, "config", "chief.env")
        self.state = os.path.join(self.tmp, "state", "chief")
        os.makedirs(os.path.dirname(config))
        with open(config, "w") as f:
            f.write("SESSION=work\n")
        with env_set({"TOS_CHIEF_TOS": "/opt/t os/tos", "TOS_CHIEF_CONFIG": config, "TOS_CHIEF_STATE": self.state}):
            self.m = load(root)

    def test_settings_and_state_are_where_tos_says(self):
        m = self.m
        self.assertEqual((m.SESSION, m.WHY), ("work", "SESSION=work in chief.env"))
        for path in (m.STATE_FILE, m.LOG_FILE, m.STARTED_FILE, m.POLL_LOCK, m.WORKTREES_FILE, m.CACHE):
            self.assertEqual(os.path.dirname(path), self.state, path)
        self.assertTrue(os.path.isdir(self.state))

    def test_others_are_told_to_run_tos_chief(self):
        m = self.m
        self.assertEqual(m.SELF, ["/opt/t os/tos", "chief"])
        self.assertEqual(m.tos_program(), "/opt/t os/tos")  # the tos that started it, on PATH or not
        msg = m.first_message("rereview", dict(Messages.FIELDS, chief=m.CHIEF))
        self.assertIn("threads: tos chief threads 487", msg)
        self.assertIn('When I say "close the tab", run tos chief done after', msg)
        with open(m.settings_file()) as f:
            settings = json.load(f)
        self.assertEqual(settings["hooks"]["Stop"][0]["hooks"][0]["command"], "'/opt/t os/tos' chief hook stop")
        self.assertIn("Bash(tos chief done:*)", settings["permissions"]["allow"])
        self.assertIn("Bash(tos chief threads:*)", settings["permissions"]["allow"])

    def test_a_poller_starts_before_the_network_is_up(self):
        """A session restored after a reboot starts the poller by itself, maybe before GitHub can be reached."""
        m = self.m

        def unreachable(*args, **kwargs):
            raise m.urllib.error.URLError("Network is unreachable")
        m.CFG["GH_USER"] = ""
        m.gh_get = m.gh_get_all = unreachable
        with contextlib.redirect_stdout(io.StringIO()) as out:
            m.cmd_poll(argparse.Namespace(since=None, dry_run=True, once=True))
        self.assertIn("GitHub can't be reached yet", out.getvalue())
        self.assertIn("poll error:", out.getvalue())  # it went on to its first poll

    def test_a_poller_is_known_by_either_form_of_its_command(self):
        """The poller's pane says `tos chief poll` in the tab start opened, and Python's command line in a
        session restarted since, where a shell started it."""
        m = self.m
        self.assertTrue(m.polling([{"pane_command": "/opt/t os/tos chief poll"}]))
        self.assertTrue(m.polling([{"pane_command": "python3 /home/u/.local/share/termos/chief/chief.py poll --since x"}]))
        self.assertTrue(m.polling(None))  # the panes couldn't be listed: the tab's name has to do
        self.assertFalse(m.polling([{"pane_command": "/bin/bash"}]))  # the command typed, not run
        self.assertFalse(m.polling([{"pane_command": "/opt/t os/tos chief poll", "exited": True}]))
        self.assertFalse(m.polling([{"pane_command": "python3 /d/chief/chief.py run-issue /q/doing/poll.md"}]))


class TosCopy(unittest.TestCase):
    """tos's copy of the script has the file tos-path beside it. Started by its own file name, so without the
    variables `tos chief` sets, it starts again as `tos chief ARGS` and never reads settings beside itself."""

    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.root = make_copy(self.tmp, {"SESSION": "beside"})
        self.said = os.path.join(self.tmp, "said")
        self.nowhere = os.path.join(self.tmp, "nowhere")  # a PATH with no tos on it

    def stand_in(self, folder, name="tos"):
        """A tos that writes down which one it is and what it was given, one word a line."""
        os.makedirs(folder, exist_ok=True)
        path = os.path.join(folder, name)
        with open(path, "w") as f:
            f.write(f'#!/bin/sh\nprintf "%s\\n" "$0" "$@" > "{self.said}"\n')
        os.chmod(path, 0o755)
        return path

    def wrote(self, tos):
        with open(os.path.join(self.root, "tos-path"), "w") as f:
            f.write(tos + "\n")

    def run_copy(self, *args, path=None, env=None):
        env = dict(os.environ, **(env or {}))
        if path is not None:
            env["PATH"] = path
        return subprocess.run([sys.executable, os.path.join(self.root, "chief.py"), *args], capture_output=True,
                              text=True, env=env, timeout=30)

    def given(self):
        with open(self.said) as f:
            return f.read().splitlines()

    def test_it_starts_again_through_the_tos_that_wrote_it(self):
        tos = self.stand_in(os.path.join(self.tmp, "t os"))
        self.wrote(tos)
        r = self.run_copy("run-issue", "/q/doing/a b.md", path=self.nowhere)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(self.given(), [tos, "chief", "run-issue", "/q/doing/a b.md"])

    def test_the_tos_on_path_when_the_one_that_wrote_it_is_gone(self):
        tos = self.stand_in(os.path.join(self.tmp, "bin"))
        self.wrote(os.path.join(self.tmp, "gone", "tos"))
        r = self.run_copy("poll", "--once", path=os.path.join(self.tmp, "bin"))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(self.given(), [tos, "chief", "poll", "--once"])

    def test_with_no_tos_it_stops_and_says_why(self):
        self.wrote(os.path.join(self.tmp, "gone", "tos"))
        r = self.run_copy("poll", "--once", path=self.nowhere)
        self.assertEqual(r.returncode, 1)
        self.assertIn("is tos's copy of the script", r.stderr)
        self.assertIn("Start it with tos: tos chief poll --once", r.stderr)
        # It didn't go on with the settings beside it: nothing was written there.
        self.assertEqual(sorted(os.listdir(self.root)),
                         ["chief.env", "chief.py", "config.example.env", "issues-CLAUDE.md", "tos-path"])

    def test_started_by_tos_it_runs(self):
        """`tos chief` sets the variables, and then the script does its work: it doesn't start tos again."""
        tos = self.stand_in(os.path.join(self.tmp, "bin"))
        self.wrote(tos)
        config = os.path.join(self.tmp, "config", "chief.env")
        r = self.run_copy("init", env={"TOS_CHIEF_TOS": tos, "TOS_CHIEF_CONFIG": config,
                                       "TOS_CHIEF_STATE": os.path.join(self.tmp, "state")})
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn(f"Your settings are in {config}.", r.stdout)
        self.assertFalse(os.path.exists(self.said))

    def test_a_copy_without_the_file_reads_what_is_beside_it(self):
        """The tests' copy and the repository's: no tos-path, so everything is beside the script, as before."""
        self.stand_in(os.path.join(self.tmp, "bin"))
        r = self.run_copy("init", path=os.path.join(self.tmp, "bin"))
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn(f"kept   {os.path.join(self.root, 'chief.env')} (already there)", r.stdout)
        self.assertFalse(os.path.exists(self.said))


class Init(unittest.TestCase):
    """`tos chief init`: your settings file from the example, and a prbot folder's settings and state brought over."""

    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.root = make_copy(self.tmp, {})
        self.config = os.path.join(self.root, "chief.env")
        os.remove(self.config)

    def init(self, *args):
        return subprocess.run([sys.executable, os.path.join(self.root, "chief.py"), "init", *args],
                              capture_output=True, text=True)

    def old_folder(self):
        old = os.path.join(self.tmp, "prbot")
        os.makedirs(old)
        for name, text in (("prbot.py", ""), ("config.env", "MUX=zellij\nMESSAGE_FIX=See {prbot}/bin/pr-threads {n}\n"),
                           ("state.json", '{"queue": []}'), ("poller.lock", "")):
            with open(os.path.join(old, name), "w") as f:
                f.write(text)
        return old

    def test_it_writes_the_example_once(self):
        r = self.init()
        self.assertEqual(r.returncode, 0, r.stderr)
        with open(self.config) as f, open(os.path.join(REPO, "config.example.env")) as example:
            self.assertEqual(f.read(), example.read())
        # Written is said once, and the one setting it can't work without is asked for.
        self.assertEqual(r.stdout.count(self.config + " (from "), 1, r.stdout)
        self.assertNotIn("kept", r.stdout)
        self.assertIn(f"Your settings are in {self.config}. Set REPO_DIRS there, then: ", r.stdout)
        with open(self.config, "a") as f:
            f.write("GH_USER=me\nREPO_DIRS=acme/widgets=~/src/widgets\n")
        again = self.init().stdout
        self.assertIn(f"kept   {self.config} (already there)", again)
        self.assertIn(f"Your settings are in {self.config}. Next: ", again)  # REPO_DIRS is set: nothing to ask for
        with open(self.config) as f:
            self.assertIn("GH_USER=me\n", f.read())

    def test_from_brings_a_prbot_folder_over(self):
        r = self.init("--from", self.old_folder())
        self.assertEqual(r.returncode, 0, r.stderr)
        with open(self.config) as f:
            self.assertTrue(f.read().startswith("MUX=zellij\n"))
        with open(os.path.join(self.root, "state.json")) as f:
            self.assertEqual(f.read(), '{"queue": []}')
        self.assertFalse(os.path.exists(os.path.join(self.root, "worktrees.json")))  # prbot had none
        self.assertIn("uses {prbot}. Write {chief} threads {n} where it says {prbot}/bin/pr-threads {n}", r.stdout)
        # prbot could open its tabs in zellij, and these settings say so: chief says what to do about the line.
        self.assertIn("note: MUX=zellij in chief.env, but chief only opens its tabs in tos now. Remove that line "
                      f"from {self.config}", r.stdout)
        # The settings file was written from prbot's: that's said, and not followed by "kept ... (already there)".
        self.assertIn(f"wrote  {self.config} (from ", r.stdout)
        self.assertNotIn("kept", r.stdout)
        self.assertIn("Set REPO_DIRS there", r.stdout)  # this prbot folder's settings have none

    def test_from_settings_with_repo_dirs_ask_for_nothing(self):
        old = self.old_folder()
        with open(os.path.join(old, "config.env"), "a") as f:
            f.write("REPO_DIRS=acme/widgets=~/src/widgets\n")
        out = self.init("--from", old).stdout
        self.assertNotIn("Set REPO_DIRS", out)
        self.assertIn(f"Your settings are in {self.config}. Next: ", out)

    def test_from_refuses_while_prbots_poller_runs(self):
        import fcntl
        old = self.old_folder()
        with open(os.path.join(old, "poller.lock")) as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            r = self.init("--from", old)
        self.assertEqual(r.returncode, 1)
        self.assertIn("prbot's poller is still running", r.stderr)
        self.assertFalse(os.path.exists(self.config))

    def test_from_a_folder_that_isnt_prbot(self):
        r = self.init("--from", self.tmp)
        self.assertEqual(r.returncode, 1)
        self.assertIn("isn't a prbot folder", r.stderr)


class Issues(unittest.TestCase):
    """The issue queue: Markdown files that go from todo to doing to done. The session's tab list and the opening of
    a tab are stand-ins here; Session.test_an_issue_round uses real ones."""

    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.queue = os.path.join(self.tmp, "queue")
        self.work = os.path.join(self.tmp, "work")
        os.makedirs(self.work)
        self.m = load(make_copy(self.tmp, {"SESSION": "s", "ISSUES_DIR": self.queue}))
        self.m.ensure_issue_dirs()
        self.tabs = [{"name": "tos-chief"}]  # what the session lists; None when it can't be listed
        self.opened, self.logged, self.notified = [], [], []
        self.m.tabs_or_none = lambda: self.tabs
        self.m.spawn_issue = self.spawn
        self.m.log = self.logged.append
        self.m.notify = lambda title, body="": self.notified.append(title)
        self.memo = {}

    def spawn(self, path):
        self.opened.append(path)
        self.tabs.append({"name": self.m.issue_tab_name(path)})

    def issue(self, name, text=None, age=60, state="todo"):
        """Writes an issue file, last changed `age` seconds ago."""
        path = os.path.join(self.queue, state, name)
        with open(path, "w") as f:
            f.write(text if text is not None else f"---\nrepo: {self.work}\n---\n# Fix the thing\n\nIt is broken.\n")
        old = time.time() - age
        os.utime(path, (old, old))
        return path

    def files(self, state):
        return sorted(os.listdir(os.path.join(self.queue, state)))

    def step(self):
        self.m.issues_step(self.memo)

    def close_tabs(self):
        self.tabs[:] = [{"name": "tos-chief"}]

    def test_the_folders_are_made_and_the_guide_is_the_one_that_comes_with_tos(self):
        for state in ("todo", "doing", "done"):
            self.assertTrue(os.path.isdir(os.path.join(self.queue, state)))
        guide = os.path.join(self.queue, "CLAUDE.md")
        with open(os.path.join(REPO, "issues-CLAUDE.md")) as f:
            ours = f.read()

        def read():
            with open(guide) as f:
                return f.read()

        self.assertEqual(read(), ours)
        logged = []
        self.m.log = logged.append
        self.m.ensure_issue_dirs()  # the same text: nothing to do, nothing logged
        self.assertEqual((read(), logged), (ours, []))
        # A guide from an older tos, or one changed by hand, is replaced, and the log says so.
        with open(guide, "w") as f:
            f.write("mine\n")
        self.m.ensure_issue_dirs()
        self.assertEqual(read(), ours)
        self.assertEqual(len(logged), 1)
        self.assertIn("replaced", logged[0])
        # A folder with no guide gets one, without a line in the log.
        os.remove(guide)
        self.m.ensure_issue_dirs()
        self.assertEqual((read(), len(logged)), (ours, 1))

    def test_reading_an_issue(self):
        m = self.m
        self.assertEqual(m.read_issue(self.issue("a.md")), (self.work, "Fix the thing"))
        home = os.path.join(os.environ["HOME"], "proj")
        os.makedirs(home, exist_ok=True)
        quoted = self.issue("b.md", '---\nother: 1\nRepo: "~/proj"\n---\nNo heading here.\n')
        self.assertEqual(m.read_issue(quoted), (home, "b"))  # ~ is your home; no heading: the file's name
        for text, why in (("# No top\n", "no `repo:` line"), ("---\nrepo: /nowhere/at/all\n---\n", "isn't a folder"),
                          (f"---\nrepo: {self.work}\n# Never closed\n", "no `repo:` line")):
            with self.assertRaises(m.ChiefError) as e:
                m.read_issue(self.issue("c.md", text))
            self.assertIn(why, str(e.exception))

    def test_the_tab_is_named_after_the_file(self):
        name = self.m.issue_tab_name
        self.assertEqual(name("/q/todo/2026-12-27-1530-termos-docs-width.md"), "iss-termos-docs-width")
        self.assertEqual(name("/q/todo/0-do this first.md"), "iss-do-this-first")
        self.assertEqual(name("/q/todo/2026-12-27-a-very-long-name-that-goes-on-and-on.md"), "iss-a-very-long-name-that-go")
        self.assertEqual(name("/q/todo/2026-12-27.md"), "iss-issue")
        for tab in ("iss-termos-docs-width", "rev-12"):
            self.assertTrue(self.m.is_chief_tab(tab), tab)  # done and the hooks work in both
        self.assertFalse(self.m.is_chief_tab("notes"))

    def test_the_log_names_the_folder_as_you_write_it(self):
        home = os.path.expanduser("~")
        tilde = self.m.tilde
        self.assertEqual(tilde(os.path.join(home, "tos-issues")), "~/tos-issues")
        self.assertEqual(tilde(home), "~")
        self.assertEqual(tilde("/elsewhere/tos-issues"), "/elsewhere/tos-issues")
        self.assertEqual(tilde(home + "-other/x"), home + "-other/x")  # a folder whose name only starts like home

    def test_one_at_a_time_oldest_first(self):
        self.issue("2026-01-02-0900-b-second.md")
        self.issue("2026-01-01-0900-a-first.md")
        self.step()
        self.assertEqual((self.files("todo"), self.files("doing")),
                         (["2026-01-02-0900-b-second.md"], ["2026-01-01-0900-a-first.md"]))
        self.assertEqual(self.opened, [os.path.join(self.queue, "doing", "2026-01-01-0900-a-first.md")])
        # Its tab is open, also once Claude has finished its first pass ("* "): nothing moves.
        self.step()
        self.tabs[-1]["name"] = "* iss-a-first"
        self.step()
        self.assertEqual(len(self.opened), 1)
        self.assertEqual(self.files("done"), [])
        # The tab closes: that issue is done, and the next one starts.
        self.close_tabs()
        self.step()
        self.assertEqual((self.files("todo"), self.files("doing"), self.files("done")),
                         ([], ["2026-01-02-0900-b-second.md"], ["2026-01-01-0900-a-first.md"]))
        self.assertIn("issue done: 2026-01-01-0900-a-first.md (its tab closed)", self.logged)
        self.assertEqual(self.notified, ["tos chief: started issue - Fix the thing"] * 2)

    def test_a_file_just_written_waits(self):
        path = self.issue("2026-01-01-new.md", age=0)
        self.issue("2026-01-02-older-but-later-in-line.md")
        self.step()
        self.assertEqual((self.opened, len(self.files("todo"))), ([], 2))  # the order holds: the later one waits too
        old = time.time() - 60
        os.utime(path, (old, old))
        self.step()
        self.assertEqual(self.files("doing"), ["2026-01-01-new.md"])

    def test_a_file_that_cant_start_is_skipped_and_said_once(self):
        bad = self.issue("2026-01-01-bad.md", "# No repo line\n")
        self.issue("2026-01-02-good.md")
        self.step()
        self.assertEqual((self.files("todo"), self.files("doing")), (["2026-01-01-bad.md"], ["2026-01-02-good.md"]))
        self.close_tabs()
        self.step()
        self.step()
        cant = [n for n in self.notified if n == "tos chief: can't start issue 2026-01-01-bad.md"]
        self.assertEqual(len(cant), 1, self.notified)
        # Changed, and still wrong: said again.
        self.issue("2026-01-01-bad.md", "# Still no repo line\n", age=30)
        self.step()
        self.assertEqual(self.notified.count("tos chief: can't start issue 2026-01-01-bad.md"), 2)
        self.assertEqual(self.files("todo"), ["2026-01-01-bad.md"])
        self.assertTrue(os.path.exists(bad))

    def test_tabs_that_cant_be_listed_change_nothing(self):
        self.issue("2026-01-01-a.md")
        self.issue("2026-01-02-b.md")
        self.step()
        self.tabs = None  # the call failed: that's not "the tab closed"
        self.step()
        self.assertEqual((self.files("doing"), self.files("done"), len(self.opened)), (["2026-01-01-a.md"], [], 1))

    def test_an_issue_left_in_doing_without_a_tab_starts_again(self):
        """A poller that has just started never saw the tab: the session ended under the issue, so it isn't done."""
        self.issue("2026-01-01-a.md", state="doing")
        self.step()
        self.assertEqual((self.files("doing"), self.files("done")), (["2026-01-01-a.md"], []))
        self.assertEqual(self.opened, [os.path.join(self.queue, "doing", "2026-01-01-a.md")])
        self.assertTrue(any("back in todo" in line for line in self.logged), self.logged)
        # A poller that starts while the tab is open sees it, and so knows when it closes.
        self.memo = {}
        self.step()
        self.close_tabs()
        self.step()
        self.assertEqual(self.files("done"), ["2026-01-01-a.md"])

    def test_a_tab_that_cant_be_opened_puts_the_issue_back(self):
        def fails(path):
            raise RuntimeError("tos new-tab failed")
        self.m.spawn_issue = fails
        self.issue("2026-01-01-a.md")
        self.step()
        self.step()
        self.assertEqual((self.files("todo"), self.files("doing")), (["2026-01-01-a.md"], []))
        self.assertEqual(len([line for line in self.logged if "could not open its tab" in line]), 1, self.logged)

    def test_a_name_already_in_done_gets_a_number(self):
        self.issue("2026-01-01-a.md", state="done")
        self.issue("2026-01-01-a.md")
        self.step()
        self.close_tabs()
        self.step()
        self.assertEqual(self.files("done"), ["2026-01-01-a-2.md", "2026-01-01-a.md"])

    def depends(self, *names):
        """The text of an issue file that depends on the issues called `names`."""
        return f"---\nrepo: {self.work}\ndepends: {', '.join(names)}\n---\n# Fix the thing\n"

    def solve(self):
        """The open issue's Claude writes its result, and its tab closes."""
        (name,) = self.files("doing")
        with open(os.path.join(self.queue, "doing", name), "a") as f:
            f.write("\n## Result\n\nFixed.\n")
        self.close_tabs()

    def started(self):
        return [os.path.basename(p) for p in self.opened]

    def test_reading_the_depends_line(self):
        depends = self.m.issue_depends
        self.assertEqual(depends(self.issue("a.md")), [])
        self.assertEqual(depends(self.issue("b.md", self.depends("x.md", "y", "done/z.md", '"q.md"'))),
                         ["x.md", "y.md", "z.md", "q.md"])  # .md may be left out; a folder in front doesn't matter
        self.assertEqual(depends(self.issue("c.md", f"---\nDepends: [x.md, y.md]\nrepo: {self.work}\n---\n")),
                         ["x.md", "y.md"])
        self.assertEqual(depends(self.issue("d.md", "# No top\n\ndepends: x.md\n")), [])  # only between the --- lines

    def test_an_issue_starts_after_the_issue_it_depends_on(self):
        """The issue's own example: by name the button is first, but it needs the endpoint."""
        button, endpoint = "2026-12-27-1500-widgets-add-export-button.md", "2026-12-27-1501-widgets-add-export-endpoint.md"
        self.issue(button, self.depends(endpoint))
        self.issue(endpoint)
        self.step()
        self.assertEqual((self.files("todo"), self.files("doing")), ([button], [endpoint]))
        self.assertTrue(any(f"(first, because {button} depends on it)" in line for line in self.logged), self.logged)
        self.solve()
        self.step()
        self.assertEqual((self.files("doing"), self.files("done")), ([button], [endpoint]))
        self.assertEqual(self.started(), [endpoint, button])
        self.assertEqual(self.notified, ["tos chief: started issue - Fix the thing"] * 2)  # nothing was skipped

    def test_a_dependency_is_pulled_in_front_of_issues_between(self):
        self.issue("1-a.md", self.depends("3-c"))
        self.issue("2-b.md")
        self.issue("3-c.md", self.depends("4-d.md"))  # a chain: a needs c, c needs d
        self.issue("4-d.md")
        for _ in range(4):
            self.step()
            self.solve()
        self.assertEqual(self.started(), ["4-d.md", "3-c.md", "1-a.md", "2-b.md"])

    def test_every_dependency_must_be_done(self):
        self.issue("1-a.md", self.depends("2-b.md", "3-c.md"))
        self.issue("2-b.md")
        self.issue("3-c.md")
        for _ in range(3):
            self.step()
            self.solve()
        self.assertEqual(self.started(), ["2-b.md", "3-c.md", "1-a.md"])

    def test_done_without_a_result_is_not_fulfilled(self):
        self.issue("1-a.md", self.depends("2-b.md"))
        self.issue("2-b.md")
        self.step()
        self.close_tabs()  # closed before Claude wrote "## Result"
        self.step()
        self.step()
        self.assertEqual((self.files("todo"), self.files("doing"), self.files("done")), (["1-a.md"], [], ["2-b.md"]))
        why = 'issue 1-a.md skipped: it depends on 2-b.md, which is in done/ without a "## Result" section'
        self.assertEqual(self.logged.count(why), 1, self.logged)
        self.assertEqual(self.notified.count("tos chief: can't start issue 1-a.md"), 1)
        # The section is added by hand: the issue starts.
        with open(os.path.join(self.queue, "done", "2-b.md"), "a") as f:
            f.write("\n## Result\n\nDone by hand.\n")
        self.step()
        self.assertEqual(self.files("doing"), ["1-a.md"])

    def test_an_issue_whose_dependency_cant_be_met_waits_and_the_next_starts(self):
        self.issue("1-missing.md", self.depends("nowhere.md"))
        self.issue("2-bad-dep.md", self.depends("3-bad.md"))
        self.issue("3-bad.md", "# No repo line\n")
        self.issue("4-self.md", self.depends("4-self.md"))
        self.issue("5-x.md", self.depends("6-y.md"))
        self.issue("6-y.md", self.depends("7-z.md"))
        self.issue("7-z.md", self.depends("5-x.md"))
        self.issue("8-good.md")
        self.step()
        self.assertEqual(self.started(), ["8-good.md"])
        self.assertEqual(len(self.files("todo")), 7)
        said = "\n".join(self.logged)
        self.assertIn("issue 1-missing.md skipped: it depends on nowhere.md, which is in neither todo/ nor done/", said)
        self.assertIn("issue 2-bad-dep.md skipped: it depends on 3-bad.md, which can't start: it has no `repo:`", said)
        self.assertIn("issue 4-self.md skipped: it depends on itself", said)
        self.assertIn("issue 5-x.md skipped: it depends on 6-y.md, which can't start: it depends on 7-z.md, which "
                      "can't start: issues depend on each other: 5-x.md -> 6-y.md -> 7-z.md -> 5-x.md", said)
        # Each is said once, however often the poller looks.
        before = len(self.notified)
        self.solve()
        self.step()
        self.step()
        self.assertEqual(len(self.notified), before)
        # The missing issue is written: it goes first, then the one that waited for it.
        self.issue("nowhere.md")
        self.step()
        self.solve()
        self.step()
        self.assertEqual(self.started(), ["8-good.md", "nowhere.md", "1-missing.md"])

    def test_a_dependency_just_written_waits(self):
        self.issue("1-a.md", self.depends("2-b.md"))
        dep = self.issue("2-b.md", "---\nrepo: /half-writ", age=0)
        self.issue("3-c.md")
        self.step()
        self.assertEqual((self.opened, self.notified), ([], []))  # nothing starts out of order, nothing is reported
        self.issue("2-b.md")
        self.step()
        self.assertEqual(self.started(), ["2-b.md"])
        self.assertTrue(os.path.exists(dep.replace("todo", "doing")))

    def repo(self, name):
        """Another folder for issues to name, beside self.work."""
        path = os.path.join(self.tmp, name)
        os.makedirs(path, exist_ok=True)
        return path

    def for_repo(self, folder, *depends):
        return f"---\nrepo: {folder}\n" + (f"depends: {', '.join(depends)}\n" if depends else "") + "---\n# Fix it\n"

    def close_tab(self, name):
        self.tabs[:] = [t for t in self.tabs if t["name"] != name]

    def test_issues_for_different_repositories_are_solved_at_the_same_time(self):
        """The issue's own example: two issues for termos, and one for claude-plugins between them."""
        termos, plugins = self.repo("termos"), self.repo("claude-plugins")
        help_text, logo, rename = ("2026-12-27-1600-termos-fix-the-help-text.md",
                                   "2026-12-27-1601-claude-plugins-add-a-logo.md",
                                   "2026-12-27-1602-termos-rename-a-command.md")
        self.issue(help_text, self.for_repo(termos))
        self.issue(logo, self.for_repo(plugins))
        self.issue(rename, self.for_repo(termos))
        self.step()
        self.assertEqual((self.files("todo"), self.files("doing")), ([rename], [help_text, logo]))
        self.step()
        self.assertEqual(self.started(), [help_text, logo])
        # The help-text issue's tab closes, the logo issue's stays open: the rename issue starts.
        self.close_tab("iss-termos-fix-the-help-text")
        self.step()
        self.assertEqual((self.files("todo"), self.files("doing"), self.files("done")),
                         ([], [logo, rename], [help_text]))
        self.assertEqual(self.notified, ["tos chief: started issue - Fix it"] * 3)  # waiting is not reported

    def test_the_same_folder_written_another_way_is_the_same_repository(self):
        termos = self.repo("termos")
        os.symlink(termos, os.path.join(self.tmp, "link"))
        self.issue("1-a.md", self.for_repo(termos))
        self.issue("2-b.md", self.for_repo(os.path.join(self.tmp, "link")))
        self.issue("3-c.md", self.for_repo(termos + os.sep + "." + os.sep))
        self.step()
        self.assertEqual(self.started(), ["1-a.md"])

    def test_an_issue_being_solved_when_the_poller_starts_holds_its_repository(self):
        termos, plugins = self.repo("termos"), self.repo("claude-plugins")
        self.issue("1-a.md", self.for_repo(termos), state="doing")
        self.tabs.append({"name": "iss-a"})
        self.issue("2-b.md", self.for_repo(termos))
        self.issue("3-c.md", self.for_repo(plugins))
        self.step()
        self.assertEqual((self.files("todo"), self.files("doing")), (["2-b.md"], ["1-a.md", "3-c.md"]))

    def test_an_issue_waits_for_a_dependency_being_solved_in_another_repository(self):
        """The button (termos) needs the endpoint (plugins). While it waits it keeps termos's place, so the later
        termos issue doesn't go in front of it, and nothing is reported as skipped."""
        termos, plugins, other = self.repo("termos"), self.repo("claude-plugins"), self.repo("other")
        self.issue("1-button.md", self.for_repo(termos, "2-endpoint.md"))
        self.issue("2-endpoint.md", self.for_repo(plugins))
        self.issue("3-later.md", self.for_repo(termos))
        self.issue("4-other.md", self.for_repo(other))
        self.step()
        self.step()
        self.assertEqual(self.started(), ["2-endpoint.md", "4-other.md"])
        self.assertFalse([line for line in self.logged if "skipped" in line], self.logged)
        with open(os.path.join(self.queue, "doing", "2-endpoint.md"), "a") as f:
            f.write("\n## Result\n\nDone.\n")
        self.close_tab("iss-endpoint")
        self.step()
        self.assertEqual((self.files("todo"), self.started()[2:]), (["3-later.md"], ["1-button.md"]))

    def test_two_issues_with_the_same_tab_name_are_not_open_together(self):
        termos, plugins = self.repo("termos"), self.repo("claude-plugins")
        self.issue("2026-01-01-0900-fix-the-export-button-in-the-toolbar.md", self.for_repo(termos))
        self.issue("2026-01-02-0900-fix-the-export-button-in-the-menu.md", self.for_repo(plugins))
        self.assertEqual(len({self.m.issue_tab_name(os.path.join(self.queue, "todo", n)) for n in self.files("todo")}), 1)
        self.step()
        self.assertEqual(len(self.opened), 1)
        self.close_tabs()
        self.step()
        self.assertEqual((len(self.opened), len(self.files("done"))), (2, 1))

    def test_ls_says_which_issue_a_repository_waits_for(self):
        import contextlib
        import io
        termos, plugins = self.repo("termos"), self.repo("claude-plugins")
        self.issue("1-a.md", self.for_repo(termos), state="doing")
        self.issue("2-b.md", self.for_repo(termos))
        self.issue("3-c.md", self.for_repo(plugins))
        self.issue("4-d.md", self.for_repo(plugins))
        self.m.chief_tabs = lambda: []
        self.m.list_tabs = lambda: []
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.m.cmd_ls(None)
        lines = [line.split(None, 2)[2] for line in out.getvalue().splitlines() if line.startswith(("  todo", "  doing"))]
        self.assertEqual(lines, ["Fix it", "Fix it (after 1-a.md)", "Fix it", "Fix it (after 3-c.md)"])

    def test_ls_says_what_an_issue_waits_for(self):
        import contextlib
        import io
        self.issue("1-a.md", self.depends("2-b.md"))
        self.issue("2-b.md")
        self.issue("3-c.md", self.depends("nowhere.md"))
        self.m.chief_tabs = lambda: []
        self.m.list_tabs = lambda: []
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.m.cmd_ls(None)
        lines = out.getvalue().splitlines()
        self.assertTrue(any(line.endswith("Fix the thing (after 2-b.md)") for line in lines), lines)
        self.assertTrue(any(line.endswith("(skipped: it depends on nowhere.md, which is in neither todo/ nor done/)")
                            for line in lines), lines)

    def test_without_issues_dir_the_queue_is_off(self):
        tmp = tempfile.mkdtemp(dir=self.tmp)
        m = load(make_copy(tmp, {"SESSION": "s"}))
        m.tabs_or_none = lambda: self.fail("the queue is off: nothing should be asked")
        self.assertIsNone(m.issues_dir())
        m.issues_step({})

    def test_the_first_message_names_the_file(self):
        m = self.m
        msg = m.first_message("issue", dict(file="/q/doing/x.md", title="T", chief=m.CHIEF))
        self.assertTrue(msg.startswith('Solve the issue in /q/doing/x.md. When you have finished, add a "## Result"'), msg)
        self.assertIn(f'When I say "close the tab", run {m.CHIEF} done after', msg)

    def test_an_issues_tab_gets_the_docs_panes_hook(self):
        m = self.m
        with open(m.settings_file(issue=True)) as f:
            issue = json.load(f)
        with open(m.settings_file()) as f:
            pr = json.load(f)
        hook = issue["hooks"]["PostToolUse"][0]
        self.assertEqual(hook["matcher"], "Write|Edit|MultiEdit|Bash")
        self.assertTrue(hook["hooks"][0]["command"].endswith("hook --agent claude"), hook)
        self.assertEqual(issue["hooks"]["SessionStart"], [{"hooks": hook["hooks"]}])
        self.assertNotIn("PostToolUse", pr["hooks"])
        self.assertEqual(issue["hooks"]["Stop"], pr["hooks"]["Stop"])
        self.assertNotEqual(m.settings_file(issue=True), m.settings_file())

    def test_an_issue_resumed_after_a_restart_isnt_told_again(self):
        """`run-issue FILE --resume ID`, as a restored session types it: Claude goes back to the conversation,
        without the first message, and the tab closes when it exits, as the first time."""
        m = self.m
        path = os.path.join(self.tmp, "2026-01-01-0900-a.md")
        with open(path, "w") as f:
            f.write(f"---\nrepo: {self.tmp}\n---\n# A\n")
        ran, closed = [], []
        m.subprocess = types.SimpleNamespace(
            run=lambda args, **kw: ran.append(args) or types.SimpleNamespace(returncode=0))
        m.own_tab_id = lambda: 7
        m.tos_action = lambda *a, **kw: closed.append(a)
        for resume in (None, "7c1e"):
            m.cmd_run_issue(types.SimpleNamespace(file=path, resume=resume))
        first, again = [a for a in ran if "claude" in a]
        self.assertEqual(first[-3:-1], ["-n", "iss-a"])
        self.assertTrue(first[-1].startswith("Solve the issue in "), first)
        self.assertEqual(again, [*first[:-1], "--resume", "7c1e"])
        self.assertEqual(closed, [("close-tab-by-id", "7")] * 2)


class InSession(unittest.TestCase):
    """A real tos session, as chief uses it, for the tests of the classes below."""

    def setUp(self):
        if not shutil.which("tos"):
            self.skipTest("tos isn't installed")
        self.tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.session = f"chief-test-{os.getpid()}"
        self.sessions = [self.session]  # every session a test may start, ended afterwards
        # Its own socket folder and home, not the run's throwaway ones.
        self.sockets = f"/tmp/chf-{os.getpid()}-s"
        env = {"HOME": os.path.join(self.tmp, "home"), "TOS_SOCKET_DIR": self.sockets,
               "TOS_STATE_DIR": os.path.join(self.tmp, "tos-state"), "TOS_CHIEF_GITHUB_API": "http://127.0.0.1:9"}
        os.makedirs(env["HOME"])
        self.addCleanup(shutil.rmtree, self.sockets, True)
        # GitHub is out of reach: `gh auth token` gives a fake token, and the API's address is a closed port, so
        # the poller keeps retrying instead of exiting.
        fakebin = os.path.join(self.tmp, "fakebin")
        os.makedirs(fakebin)
        with open(os.path.join(fakebin, "gh"), "w") as f:
            f.write("#!/bin/sh\necho fake-token\n")
        os.chmod(os.path.join(fakebin, "gh"), 0o755)
        env["PATH"] = fakebin + os.pathsep + os.environ["PATH"]
        for k, v in env.items():
            old = os.environ.get(k)
            os.environ[k] = v
            self.addCleanup(restore_env, k, old)
        clone = os.path.join(self.tmp, "widgets")
        subprocess.run(["git", "init", "-q", clone], check=True)
        self.config = {"SESSION": self.session, "GH_USER": "tester", "REPO_DIRS": f"acme/widgets={clone}",
                       "CLOSE_GRACE_SECS": "1", "POLL_SECS": "3600"}
        self.root = make_copy(self.tmp, self.config)
        # Claude's stand-in writes down the variables the tab's pane has, then waits to be closed.
        self.out = os.path.join(self.tmp, "out")
        os.makedirs(self.out)
        with open(os.path.join(fakebin, "claude"), "w") as f:
            f.write(f'#!/bin/sh\nenv > "{self.out}/run-$TOS_CHIEF_TAB.env"\n'
                    f'pwd > "{self.out}/cwd-$TOS_CHIEF_TAB"\n'
                    f'printf "%s\\n" "$@" > "{self.out}/args-$TOS_CHIEF_TAB"\nexec sleep 300\n')
        os.chmod(os.path.join(fakebin, "claude"), 0o755)
        self.addCleanup(self.end_sessions)
        self.m = load(self.root)

    def tos(self, *args):
        return self.m.run_tos(*args)

    def end(self, session, forget=True):
        self.tos("kill", session)  # it doesn't ask (only kill-all-sessions takes -y)
        if forget:
            self.tos("delete-session", "-f", session)

    def end_sessions(self):
        """Ends every session the test may have started, then checks that no session server is left running."""
        for session in self.sessions:
            self.end(session)
        if not os.path.isdir("/proc/self"):
            return
        left = wait_for(lambda: not self.servers(), 5) or self.servers()
        if left is not True:
            for pid in left:
                os.kill(pid, 15)
            self.fail(f"session servers left running: {left}")

    def servers(self):
        """The pids of session servers using this test's socket folder, found through /proc."""
        found = []
        for pid in os.listdir("/proc"):
            if not pid.isdigit():
                continue
            try:
                with open(f"/proc/{pid}/cmdline", "rb") as f:
                    cmd = f.read()
                with open(f"/proc/{pid}/environ", "rb") as f:
                    env = f.read()
            except OSError:
                continue
            if b"__server" in cmd and self.sockets.encode() in cmd + env:
                found.append(int(pid))
        return found

    def chief(self, *args, env=None):
        r = subprocess.run([sys.executable, os.path.join(self.root, "chief.py"), *args], capture_output=True,
                           text=True, env=env)
        self.assertEqual(r.returncode, 0, r.stderr)
        return r.stdout

    def names(self, session=None):
        r = self.tos("-s", session or self.session, "action", "list-tabs", "-j")
        return [t["name"] for t in json.loads(r.stdout)] if r.returncode == 0 and r.stdout.strip() else []

    def listed(self):
        """The names of every session listed, running or exited."""
        return [line.split()[0] for line in self.tos("list-sessions", "-n").stdout.splitlines() if line.split()]


class Session(InSession):
    """Rounds in a real tos session."""

    def test_a_round(self):
        """start, a job's tab, its pane finding its own tab, "close the tab", and stop."""
        m = self.m
        # 1. start: a session whose first tab is "home", and the poller's tab. It's typed in a zellij pane, whose
        #    variables must not reach the new session's tabs.
        out = self.chief("start", env=dict(os.environ, **pane_of("zellij")))
        self.assertIn(f"poller started in tos session '{self.session}'", out)
        if os.path.isdir("/proc/self"):
            pid = wait_for(lambda: poller_pid(self.root))
            with open(f"/proc/{pid}/environ", "rb") as f:
                poller_env = dict(v.decode().split("=", 1) for v in f.read().split(b"\0") if b"=" in v)
            self.assertEqual([k for k in pane_of("zellij") if k in poller_env], [])
        self.assertEqual(self.names()[0], "home")
        self.assertIn("tos-chief", self.names())
        self.assertIn("poller is already running", self.chief("start"))

        # 2. A review job opens rev-487 in the background: you stay on the tab you were on.
        active = lambda: next((t["name"] for t in m.list_tabs() if t.get("active")), None)
        before = active()
        m.spawn(m.task("review", "acme/widgets", 487, "A title", []))
        self.assertIsNotNone(m.find_tab("rev-487"))
        self.assertEqual(active(), before)
        env_file = os.path.join(self.out, "run-rev-487.env")
        self.assertTrue(wait_for(lambda: os.path.exists(env_file) and os.path.getsize(env_file)), "the tab never ran")
        # The tab went through `run`: Claude's stand-in got the first message, which says how to close the tab.
        args_file = os.path.join(self.out, "args-rev-487")
        self.assertTrue(wait_for(lambda: os.path.exists(args_file) and os.path.getsize(args_file)))
        with open(args_file) as f:
            args = f.read()
        self.assertIn("Review PR #487.", args)
        self.assertIn(f"run {m.CHIEF} done after", args)

        # 3. Inside that tab, chief finds its own tab through its pane's variables.
        with open(env_file) as f:
            pane_env = dict(line.rstrip("\n").split("=", 1) for line in f if "=" in line)
        self.assertEqual(pane_env.get(m.SESSION_VAR), self.session)
        tab = m.find_tab("rev-487")["tab_id"]
        with env_set({m.PANE_VAR: pane_env[m.PANE_VAR], m.SESSION_VAR: pane_env[m.SESSION_VAR]}):
            self.assertEqual(m.own_tab_id(), tab)

        # 4. "close the tab": done marks it ✓, and it closes after CLOSE_GRACE_SECS.
        done_env = dict(os.environ, TOS_CHIEF_TAB="rev-487", **{k: pane_env[k] for k in (m.PANE_VAR, m.SESSION_VAR)})
        self.assertIn("Closing this tab in 1s", self.chief("done", env=done_env))
        self.assertIn("✓ rev-487", self.names())
        self.assertTrue(wait_for(lambda: not any("rev-487" in n for n in self.names())), self.names())

        # 5. stop closes the poller's tab, and says so when there's none.
        self.assertIn("poller stopped", self.chief("stop"))
        self.assertNotIn("tos-chief", self.names())
        self.assertNotIn("poller", self.names())
        self.assertIn("poller not running", self.chief("stop"))

    def test_an_issue_round(self):
        """An issue in todo opens its tab in the folder it names, where Claude is told which file to solve. Closing
        the tab moves the issue to done."""
        queue = os.path.join(self.tmp, "queue")
        clone = os.path.join(self.tmp, "widgets")
        write_config(self.root, dict(self.config, ISSUES_DIR=queue))
        m = load(self.root)
        m.log = m.notify = lambda *a: None
        m.ensure_issue_dirs()
        todo = os.path.join(queue, "todo", "2026-01-01-0900-widgets-export.md")
        with open(todo, "w") as f:
            f.write(f"---\nrepo: {clone}\n---\n# Export does nothing\n")
        old = time.time() - 60
        os.utime(todo, (old, old))
        m.ensure_session()
        memo = {}

        # 1. The poller's look at the queue: the file goes to doing, and its tab opens.
        m.issues_step(memo)
        doing = os.path.join(queue, "doing", os.path.basename(todo))
        self.assertTrue(os.path.exists(doing))
        self.assertIn("iss-widgets-export", self.names())
        # 2. The tab went through `run-issue`: Claude's stand-in started in the issue's folder, may read the queue's
        #    folder, and was told the file.
        args_file = os.path.join(self.out, "args-iss-widgets-export")
        self.assertTrue(wait_for(lambda: os.path.exists(args_file) and os.path.getsize(args_file)), "the tab never ran")
        with open(args_file) as f:
            args = f.read()
        self.assertIn(f"Solve the issue in {doing}.", args)
        self.assertIn(f"--add-dir\n{queue}\n", args)
        with open(os.path.join(self.out, "cwd-iss-widgets-export")) as f:
            self.assertEqual(os.path.realpath(f.read().strip()), os.path.realpath(clone))
        # 3. While the tab is open, nothing moves. Closed, the issue is done.
        m.issues_step(memo)
        self.assertTrue(os.path.exists(doing))
        tab = next(t for t in m.list_tabs() if t["name"] == "iss-widgets-export")
        m.tos_action("close-tab-by-id", str(tab["tab_id"]))
        self.assertTrue(wait_for(lambda: "iss-widgets-export" not in self.names()), self.names())
        m.issues_step(memo)
        self.assertEqual(os.listdir(os.path.join(queue, "done")), [os.path.basename(todo)])
        self.assertEqual(os.listdir(os.path.join(queue, "doing")), [])

    def test_start_typed_elsewhere_says_where_the_poller_runs(self):
        here = dict(os.environ, **pane_of("tos"))  # a pane of another session, "outer"
        # 1. SESSION in chief.env wins over the pane it's typed in, start says why, and remembers where.
        out = self.chief("start", env=here)
        self.assertIn(f"poller started in tos session '{self.session}' (SESSION={self.session} in chief.env)", out)
        with open(os.path.join(self.root, "started")) as f:
            self.assertEqual(f.read().split(), ["tos", self.session])
        # 2. With SESSION=auto, typed in that pane while the poller runs: it says where, and starts nothing.
        write_config(self.root, dict(self.config, SESSION="auto"))
        out = self.chief("start", env=here)
        self.assertIn(f"poller is already running in tos session '{self.session}'. "
                      "To move it to tos session 'outer'", out)
        self.assertEqual(self.names().count("tos-chief"), 1)
        # 3. Every other command works where start put it, wherever it's typed.
        self.assertIn("poller stopped", self.chief("stop", env=here))
        self.assertNotIn("tos-chief", self.names())
        self.assertNotIn("poller", self.names())

    def test_session_auto_joins_the_session_you_start_it_in(self):
        user = f"user-{os.getpid()}"
        self.sessions.append(user)
        self.tos("attach", "--create-background", user)
        first = wait_for(lambda: self.names(user)[:1])
        self.assertTrue(first, "the test's own session didn't start")
        write_config(self.root, dict(self.config, SESSION="auto"))
        # 1. Typed in a tab of that session: the poller joins it. Your first tab keeps its name, and no session of
        #    chief's own is made.
        out = self.chief("start", env=dict(os.environ, **pane_of("tos", user)))
        self.assertIn(f"poller started in tos session '{user}' (you're in it)", out)
        self.assertNotIn("attach:", out)
        self.assertEqual(self.names(user)[:1], first)
        self.assertIn("tos-chief", self.names(user))
        self.assertNotIn("chief", self.listed())
        # 2. stop, typed outside any session, finds it there, and doesn't suggest ending your session.
        out = self.chief("stop")
        self.assertIn(f"poller stopped. Open Claude tabs keep running in your tos session '{user}'.", out)
        self.assertNotIn("kill-session", out)
        # 3. Your session ends. chief neither starts it again nor deletes what's saved of it.
        self.end(user, forget=False)
        self.assertTrue(wait_for(lambda: user not in self.m.running_sessions()))
        listed = self.listed()
        later = load(self.root)
        self.assertEqual((later.SESSION, later.OWNED), (user, False))
        with self.assertRaises(RuntimeError) as e:
            later.ensure_session()
        self.assertIn("chief doesn't start or delete your own sessions", str(e.exception))
        self.assertEqual(self.listed(), listed)

    def test_session_auto_outside_any_session_uses_chiefs_own(self):
        self.sessions.append("chief")
        write_config(self.root, dict(self.config, SESSION="auto"))
        # Typed in a plain terminal: chief's own session, started in the background, with its first tab "home".
        out = self.chief("start")
        self.assertIn("poller started in tos session 'chief' (outside any session, so chief's own)", out)
        self.assertIn("attach:  tos attach chief", out)
        self.assertEqual(self.names("chief")[:2], ["home", "tos-chief"])
        # Again: it's running, so it's used, not started twice.
        self.assertIn("poller is already running in tos session 'chief'", self.chief("start"))
        self.assertIn("kill-session chief", self.chief("stop"))

    def test_a_poller_in_a_tab_named_poller_is_found(self):
        """Until tos 0.4.22 the tab was named poller. A poller an older tos started there is still found: start
        starts no second one and gives the tab today's name, and stop closes it."""
        m = self.m
        self.chief("start")
        self.assertTrue(wait_for(m.poller_running))
        m.tos_action("rename-tab-by-id", str(m.poller_tab()["tab_id"]), "poller")
        self.assertTrue(wait_for(lambda: "poller" in self.names()))
        self.assertTrue(m.poller_tab())

        self.assertIn("poller is already running", self.chief("start"))
        self.assertTrue(wait_for(lambda: "poller" not in self.names()), self.names())
        self.assertEqual(self.names().count("tos-chief"), 1)

        m.tos_action("rename-tab-by-id", str(m.poller_tab()["tab_id"]), "poller")
        self.assertTrue(wait_for(lambda: "poller" in self.names()))
        self.assertIn("poller stopped", self.chief("stop"))
        self.assertFalse(m.poller_running())
        self.assertEqual(self.names(), ["home"])

    def test_a_tab_named_tos_chief_isnt_enough(self):
        """A session attached to again after it ended keeps the poller tab's name, not the poller. start opens a new
        poller tab, and an old one with a shell in it stays open, without the name."""
        m = self.m
        m.ensure_session()
        # A shell (what tos brings back), and a command that has exited (tos closes that tab itself).
        m.tos_action("new-tab", "-n", "tos-chief", "-c", self.tmp)
        m.tos_action("new-tab", "-n", "tos-chief", "--", "sh", "-c", "exit 1")
        shell_or_not = lambda: sorted(bool(any(m.running(p) for p in panes)) for _, panes in m.poller_tabs())
        self.assertTrue(wait_for(lambda: shell_or_not() == [True]), m.poller_tabs())
        self.assertIsNone(m.poller_tab())
        self.assertFalse(m.poller_running())

        out = self.chief("start")
        self.assertIn(f"poller started in tos session '{self.session}'", out)
        self.assertIn("the old poller tab had a shell in it, not the poller: it stays open, without the name", out)
        self.assertNotIn("closed the old poller tab", out)
        self.assertEqual(self.names().count("tos-chief"), 1)
        self.assertEqual(len(self.names()), 3)  # home, the shell's tab, the poller's
        self.assertTrue(wait_for(m.poller_tab))
        self.assertTrue(wait_for(m.poller_running))
        self.assertIn("poller is already running", self.chief("start"))

        # One poller at a time: a second stops at once.
        r = subprocess.run([sys.executable, os.path.join(self.root, "chief.py"), "poll"], capture_output=True,
                           text=True, timeout=30)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("the poller is already running", r.stderr)

        self.assertIn("poller stopped", self.chief("stop"))
        self.assertFalse(m.poller_running())

    def test_a_session_attached_to_again_gets_a_poller(self):
        """Ended (Ctrl+q, a reboot) and attached to again, the session has its poller tab back as a shell, with the
        poller's command typed but not run. start opens a new poller; Enter in the old tab then stops at once."""
        m = self.m
        self.chief("start")
        self.assertTrue(wait_for(m.poller_running))
        self.end(self.session, forget=False)
        self.assertTrue(wait_for(lambda: not m.poller_running()))
        self.tos("attach", "--create-background", self.session)
        self.assertTrue(wait_for(lambda: m.poller_tabs() and all(m.running(p) for p in m.poller_tabs()[0][1])),
                        "the poller tab didn't come back with a shell")
        old = m.poller_tabs()[0][1][0]["id"]
        self.assertIsNone(m.poller_tab())

        out = self.chief("start")
        self.assertIn(f"poller started in tos session '{self.session}'", out)
        self.assertIn("it stays open, without the name", out)
        self.assertTrue(wait_for(m.poller_running))
        self.assertEqual(self.names().count("tos-chief"), 1)

        screen = lambda: self.tos("-s", self.session, "action", "dump-screen", "-p", str(old)).stdout
        typed = lambda: f"{self.root}/chief.py poll" in screen().replace("\n", "")  # typed, not run
        self.assertTrue(wait_for(typed), screen())
        m.tos_action("write-chars", "-p", str(old), "\r")
        self.assertTrue(wait_for(lambda: "the poller is already running" in screen()), screen())
        self.assertEqual(self.names().count("tos-chief"), 1)


# Claude Code's stand-in in the queue's folder: it draws the input box as Claude Code 2.1.358 does, and runs the
# hooks of the settings file it's given. "issue NAME" writes an issue, "change NAME" changes one, /clear clears, and
# anything else is only answered.
WRITER = r"""#!/usr/bin/env python3
import json, os, subprocess, sys, termios, tty
hooks = json.load(open(sys.argv[sys.argv.index("--settings") + 1]))["hooks"]

def fire(event, **more):
    for entry in hooks.get(event, []):
        for h in entry["hooks"]:
            subprocess.run(h["command"], shell=True, text=True,
                           input=json.dumps(dict(more, hook_event_name=event, cwd=os.getcwd())))

def draw(typed):
    rule = "\x1b[38;2;136;136;136m" + "\u2500" * os.get_terminal_size().columns + "\x1b[0m"
    box = typed or '\x1b[2mTry "write a test for <filepath>"\x1b[0m'
    print(f"\x1b[2J\x1b[H\u25cf {said}\r\n{rule}\r\n\u276f\xa0{box}\r\n{rule}\r\n  auto mode on", end="", flush=True)

tty.setraw(0)
said, typed = "fresh", ""
fire("SessionStart", source="startup")
draw(typed)
while True:
    for c in os.read(0, 1024).decode():
        if c != "\r":
            typed += c
            continue
        line, typed = typed, ""
        if line == "/clear":
            said = "fresh"
            fire("SessionStart", source="clear")
            continue
        fire("UserPromptSubmit", prompt=line)
        verb, _, name = line.partition(" ")
        if verb in ("issue", "change"):
            path = os.path.join(os.getcwd(), "todo", name)
            with open(path, "a") as f:
                f.write("# A task\n")
            fire("PostToolUse", tool_name="Write", tool_input={"file_path": path})
        said = "answered " + line
        fire("Stop")
    draw(typed)
"""


class InputBox(unittest.TestCase):
    """What is typed in Claude Code's input box, read from the pane's screen."""

    RULE = "\x1b[0;38;2;136;136;136m" + "─" * 30 + "\x1b[0m"

    def box(self, *lines, footer="  auto mode on"):
        m = load(self.root)
        return m.input_box("\n".join(["● Done.", self.RULE, *lines, self.RULE, footer]))

    def setUp(self):
        tmp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, tmp, True)
        self.root = make_copy(tmp, {})

    def test_a_suggestion_isnt_typed(self):
        self.assertEqual(self.box("❯\xa0"), ("", False))
        self.assertEqual(self.box("❯\xa0\x1b[0;2mclose the tab\x1b[0m"), ("", False))

    def test_a_draft_is(self):
        self.assertEqual(self.box("❯\xa0also please"), ("also please", False))
        self.assertEqual(self.box("❯\xa0", "  second line")[0], "second line")
        # The 2 in a colour isn't the style "dim".
        self.assertEqual(self.box("❯\xa0\x1b[0;38;2;177;185;249m/clear\x1b[0m")[0], "/clear")
        self.assertEqual(self.box("❯\xa0\x1b[0;38;5;2m/clear\x1b[0m")[0], "/clear")

    def test_no_box(self):
        m = load(self.root)
        self.assertEqual(m.input_box("$ ls\nREADME.md"), (None, False))
        self.assertIsNone(self.box("! ls")[0])  # a shell command

    def test_working(self):
        self.assertEqual(self.box("❯", footer="  auto mode on · esc to interrupt"), ("", True))


class IssueWriters(InSession):
    """The tabs where issues are written, in a real tos session, with Claude Code's stand-in."""

    WAIT = 3

    def setUp(self):
        super().setUp()
        self.queue = os.path.join(self.tmp, "queue")
        write_config(self.root, dict(self.config, ISSUES_DIR=self.queue, ISSUE_CLEAR_SECS=str(self.WAIT)))
        self.m = load(self.root)
        self.m.ensure_issue_dirs()
        self.claude = os.path.join(self.tmp, "writer")
        with open(self.claude, "w") as f:
            f.write(WRITER)
        os.chmod(self.claude, 0o755)
        # `tos claude`, which becomes Claude Code with a settings file of its own.
        self.tos_claude = os.path.join(self.tmp, "launcher", "tos")
        os.makedirs(os.path.dirname(self.tos_claude))
        with open(self.tos_claude, "w") as f:
            f.write(f'#!/bin/sh\nexec "{self.claude}" --settings "{self.tmp}/{self.m.WRITER_SETTINGS}"\n')
        os.chmod(self.tos_claude, 0o755)
        # As `tos claude` writes it there: crates/tos/src/agents.rs.
        self.settings = os.path.join(self.tmp, self.m.WRITER_SETTINGS)
        os.makedirs(os.path.dirname(self.settings))
        hook = [{"hooks": [{"type": "command", "command": f"{sys.executable} {self.root}/chief.py hook queue"}]}]
        with open(self.settings, "w") as f:
            json.dump({"hooks": dict.fromkeys(("SessionStart", "UserPromptSubmit", "PostToolUse", "Stop"), hook)}, f)
        self.m.ensure_session()

    def open(self, name, by_command=True):
        """A tab with the stand-in, opened with `tos claude` as its command or typed at its shell. Returns its pane."""
        if by_command:
            self.m.tos_action("new-tab", "-n", name, "-c", self.queue, "--", self.tos_claude, "claude")
        else:
            self.m.tos_action("new-tab", "-n", name, "-c", self.queue)
            self.m.tos_action("write-chars", f"{self.tos_claude} claude\r")
        pane = wait_for(lambda: next((str(p["id"]) for p in self.panes() if p["tab_name"] == name), None))
        self.assertTrue(wait_for(lambda: "fresh" in self.screen(pane)), self.screen(pane))
        return pane

    def panes(self):
        return json.loads(self.m.tos_action("list-panes", "-j").stdout)

    def screen(self, pane):
        """The pane's text, in one line: a narrow pane wraps it."""
        return self.m.tos_action("dump-screen", "-p", pane).stdout.replace("\n", "")

    def type(self, pane, text, enter=True):
        self.m.tos_action("write-chars", "-p", pane, text + ("\r" if enter else ""))

    def say(self, pane, text):
        self.type(pane, text)
        self.assertTrue(wait_for(lambda: f"answered {text}" in self.screen(pane)), self.screen(pane))

    def fresh(self, pane):
        return "● fresh" in self.screen(pane)

    def test_one_tab_is_cleared(self):
        a = self.open("a")
        self.say(a, "issue 2026-01-01-0900-widgets-one.md")
        time.sleep(self.WAIT - 1.5)
        self.assertFalse(self.fresh(a), "cleared before the wait was over")
        self.assertTrue(wait_for(lambda: self.fresh(a)), self.screen(a))
        self.assertIn("a", self.names())
        # And again, in the conversation that follows.
        self.say(a, "issue 2026-01-01-0901-widgets-two.md")
        self.assertTrue(wait_for(lambda: self.fresh(a)), self.screen(a))

    def test_of_two_tabs_that_finish_together_one_is_left(self):
        a, b = self.open("a"), self.open("b", by_command=False)
        self.type(a, "issue 2026-01-01-0900-widgets-one.md")
        self.type(b, "issue 2026-01-01-0900-gears-two.md")
        left = lambda: [n for n in self.names() if n in "ab"]
        self.assertTrue(wait_for(lambda: len(left()) == 1, 20), left())
        self.assertTrue(wait_for(lambda: self.fresh({"a": a, "b": b}[left()[0]])))
        time.sleep(self.WAIT)
        self.assertEqual(len(left()), 1)

    def test_a_fresh_tab_with_a_draft_in_it_doesnt_count(self):
        a, b = self.open("a"), self.open("b")
        self.type(a, "a new task", enter=False)
        self.say(b, "issue 2026-01-01-0900-widgets-one.md")
        self.assertTrue(wait_for(lambda: self.fresh(b)), self.screen(b))
        self.assertIn("a new task", self.screen(a))
        self.assertTrue({"a", "b"} <= set(self.names()))

    def test_what_you_type_keeps_the_conversation(self):
        a, b, c = self.open("a"), self.open("b"), self.open("c")
        for pane, name in ((a, "one"), (b, "two"), (c, "three")):
            self.say(pane, f"issue 2026-01-01-0900-widgets-{name}.md")
        self.type(a, "also please", enter=False)  # a draft
        self.say(b, "why that name?")  # a message, whose reply writes no issue
        # A draft typed and taken back: the stand-in has no Backspace, so /clear by hand, which ends the wait too.
        self.type(c, "/clear")
        time.sleep(self.WAIT + 4)
        self.assertIn("also please", self.screen(a))
        self.assertIn("answered issue", self.screen(a))
        self.assertIn("answered why that name?", self.screen(b))
        self.assertTrue({"a", "b", "c"} <= set(self.names()), self.names())
        # Changing the issue it wrote counts as writing it: c is fresh, so b closes.
        self.say(b, "change 2026-01-01-0900-widgets-two.md")
        self.assertTrue(wait_for(lambda: "b" not in self.names()), self.names())

    def test_a_reply_that_wrote_no_issue_changes_nothing(self):
        with open(os.path.join(self.queue, "todo", "2026-01-01-0800-widgets-old.md"), "w") as f:
            f.write("# An older issue\n")
        a, b = self.open("a"), self.open("b")
        self.say(a, "what is open?")
        self.say(b, "change 2026-01-01-0800-widgets-old.md")  # not one this conversation wrote
        time.sleep(self.WAIT + 3)
        self.assertIn("answered what is open?", self.screen(a))
        self.assertIn("answered change", self.screen(b))

    def test_a_claude_typed_at_a_shell_is_cleared(self):
        a = self.open("a", by_command=False)
        self.say(a, "issue 2026-01-01-0900-widgets-one.md")
        self.assertTrue(wait_for(lambda: self.fresh(a)), self.screen(a))

    def test_a_split_tab_is_cleared_not_closed(self):
        a, b = self.open("a"), self.open("b")
        self.m.tos_action("new-pane")  # a shell of yours, in b's tab
        self.say(b, "issue 2026-01-01-0900-widgets-one.md")
        self.assertTrue(wait_for(lambda: self.fresh(b)), self.screen(b))
        self.assertIn("b", self.names())
        self.assertTrue(self.fresh(a))

    def test_which_shell_commands_write_an_issue(self):
        m, todo = self.m, os.path.join(self.queue, "todo")
        name = "2026-01-01-0900-widgets-one.md"
        path = os.path.join(todo, name)
        with open(path, "w") as f:
            f.write("# One\n")
        wrote = lambda command, known=(), created=(): m.issues_written(
            {"tool_input": {"command": command}, "duration_ms": 50}, known, created)
        heredoc = "cat > todo/$(date +%Y-%m-%d-%H%M)-widgets-one.md <<'E'"
        self.assertEqual(wrote(heredoc), [name])
        self.assertEqual(wrote("ls todo"), [])  # another tab's
        self.assertEqual(wrote(f"sed -i s/a/b/ todo/{name}", known=[name]), [])
        self.assertEqual(wrote(f"sed -i s/a/b/ todo/{name}", known=[name], created=[name]), [name])
        # The poller has moved it: still this command's, by the time it was written.
        os.rename(path, os.path.join(self.queue, "doing", name))
        self.assertEqual(wrote(heredoc), [name])
        # Only read, a while after it was written.
        old = time.time() - 60
        os.utime(os.path.join(self.queue, "doing", name), (old, old))
        self.assertEqual(wrote(f"cat doing/{name}"), [])


def poller_pid(root):
    """The pid of the poller running from `root`, found through /proc."""
    want = os.path.join(root, "chief.py")
    for pid in os.listdir("/proc"):
        try:
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                args = f.read().split(b"\0")
        except OSError:
            continue
        if want.encode() in args and b"poll" in args:
            return int(pid)
    return None


def restore_env(key, old):
    if old is None:
        os.environ.pop(key, None)
    else:
        os.environ[key] = old


if __name__ == "__main__":
    unittest.main()
