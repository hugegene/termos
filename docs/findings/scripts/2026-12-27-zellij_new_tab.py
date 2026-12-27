#!/usr/bin/env python3
"""Does `zellij -s SESSION action new-tab -n NAME -c FOLDER -- COMMAND`, which is what `tos chief` runs to open a
tab, give a tab that runs the command? Run against one zellij program, in a throwaway home and socket folder.

Usage: python3 -I 2026-12-27-zellij_new_tab.py ZELLIJ_PROGRAM CASE [ROWSxCOLS] [SECONDS]

CASE says who is attached to the session when new-tab runs:
  background   nobody, ever: the session is started with `attach --create-background` (chief's own session)
  attached     a client, in a pseudo-terminal of ROWSxCOLS (default 40x120): start typed in your own session
  detached     nobody now: a client was attached, and its terminal went away
  late-attach  as background, and then a client attaches: are the tab and its command still there?
SECONDS is how long to wait between the session being ready and new-tab (default 0). The pseudo-terminal doesn't
answer the questions zellij's client asks its terminal, so the client takes a moment to finish attaching: use 3
with `attached`.

Finding: docs/findings/2026-12-27-zellij-new-tab-needs-a-client.md
"""
import fcntl, json, os, pty, shutil, signal, struct, subprocess, sys, tempfile, termios, time

zellij, case = sys.argv[1], sys.argv[2]
rows, cols = (int(x) for x in (sys.argv[3] if len(sys.argv) > 3 else "40x120").split("x"))
tmp = tempfile.mkdtemp(prefix="zp-")  # socket paths must stay short, so in the system's temporary folder
session = f"zp{os.getpid()}"
env = {k: v for k, v in os.environ.items()
       if k not in ("TOS_SESSION", "TOS_PANE_ID", "ZELLIJ", "ZELLIJ_SESSION_NAME", "ZELLIJ_PANE_ID")
       and not k.startswith("TOS_CHIEF_") and not k.startswith("CLAUDE")}
env.update(HOME=os.path.join(tmp, "home"), ZELLIJ_SOCKET_DIR=os.path.join(tmp, "s"), TERM="xterm-256color")
os.makedirs(env["HOME"])
os.makedirs(env["ZELLIJ_SOCKET_DIR"])
log = f"/tmp/zellij-{os.getuid()}/zellij-log/zellij.log"
log_from = os.path.getsize(log) if os.path.exists(log) else 0


def z(*args, timeout=15):
    try:
        return subprocess.run([zellij, *args], capture_output=True, text=True, env=env, timeout=timeout)
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(args, -1, "", "TIMED OUT")


def action(*args):
    return z("-s", session, "action", *args)


def running():
    out = z("list-sessions", "-n").stdout
    return any(l.split()[0] == session and "EXITED" not in l for l in out.splitlines() if l.split())


def wait(check, secs=8):
    end = time.time() + secs
    while time.time() < end:
        if check():
            return True
        time.sleep(0.2)
    return False


client = None


def attach():
    """`zellij attach --create SESSION` in a pseudo-terminal of rows x cols, its output read and thrown away."""
    global client
    pid, fd = pty.fork()
    if pid == 0:
        fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
        os.execve(zellij, [zellij, "attach", "--create", session], env)
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
    os.set_blocking(fd, False)
    client = (pid, fd)


def drain():
    if client:
        try:
            while os.read(client[1], 65536):
                pass
        except (BlockingIOError, OSError):
            pass


print(f"== {z('--version').stdout.strip()}  case={case}  size={rows}x{cols}")
if case in ("background", "late-attach"):
    r = z("attach", "--create-background", session)
    print("create-background:", r.returncode, (r.stdout + r.stderr).strip()[:200])
else:
    attach()
ok = wait(lambda: (drain(), running() and action("list-tabs", "-j").returncode == 0)[1])
print("session running:", ok)
if case == "detached":
    time.sleep(1)
    os.kill(client[0], signal.SIGHUP)  # the terminal goes away: the client detaches, the session stays
    time.sleep(1)
    drain()
    print("after the client left, session running:", running())

delay = float(sys.argv[4]) if len(sys.argv) > 4 else 0
end = time.time() + delay
while time.time() < end:
    drain()
    time.sleep(0.1)
print(f"waited {delay:g}s before new-tab")
marker = os.path.join(tmp, "ran")
r = action("new-tab", "-n", "probe", "-c", tmp, "--", "sh", "-c", f"pwd > {marker}; exec sleep 300")
print("new-tab: exit", r.returncode, "stdout", repr(r.stdout.strip()), "stderr", repr(r.stderr.strip()[:300]))
ran = wait(lambda: (drain(), os.path.exists(marker))[1], 5)
print("the tab's command ran:", ran, open(marker).read().strip() if ran else "")
r = action("list-tabs", "-j", "-s")
try:
    print("tabs:", [(t.get("tab_id"), t.get("name")) for t in json.loads(r.stdout)])
except ValueError:
    print("list-tabs:", r.returncode, r.stdout[:300], r.stderr[:300])
r = action("list-panes", "-j", "-c", "-s", "-t")
try:
    print("panes:", [(p.get("tab_id"), p.get("pane_command"), "held" if p.get("is_held") else "",
                      "exited" if p.get("exited") else "") for p in json.loads(r.stdout) if not p.get("is_plugin")])
except ValueError:
    print("list-panes:", r.returncode, r.stdout[:300], r.stderr[:300])

if case == "late-attach":  # a client attaches after the tab was opened: is the tab still there, still running?
    attach()
    end = time.time() + 4
    while time.time() < end:
        drain()
        time.sleep(0.1)
    r = action("list-tabs", "-j", "-s")
    try:
        print("after a client attached, tabs:", [(t.get("tab_id"), t.get("name")) for t in json.loads(r.stdout)])
    except ValueError:
        print("list-tabs:", r.returncode, r.stdout[:300], r.stderr[:300])
    r = action("list-panes", "-j", "-c", "-s", "-t")
    try:
        print("after a client attached, panes:",
              [(p.get("tab_id"), p.get("pane_command"), "held" if p.get("is_held") else "",
                "exited" if p.get("exited") else "") for p in json.loads(r.stdout) if not p.get("is_plugin")])
    except ValueError:
        print("list-panes:", r.returncode, r.stdout[:300], r.stderr[:300])

if os.path.exists(log):
    with open(log, errors="replace") as f:
        f.seek(log_from)
        lines = [l.rstrip() for l in f if ("ERROR" in l or "WARN" in l or l.startswith("    ") or "Caused" in l)
                 and "plugin" not in l.lower() and "wasm" not in l]
    print("zellij.log (errors and warnings):")
    # Without the lines every background session logs as it starts, whether or not new-tab works.
    usual = ("client id", "caused by", "active tab not found", "controlling terminal", "non-fatal")
    for l in [l for l in lines if not any(u in l.lower() for u in usual)][-6:]:
        print("   ", l[:230])

z("kill-session", session)
if client:
    try:
        os.kill(client[0], signal.SIGKILL)
        os.waitpid(client[0], 0)
    except OSError:
        pass
wait(lambda: not running(), 5)
z("delete-session", "--force", session)
# Anything of this run's session that is still there (its name has this process's id, so it is nobody else's).
left = subprocess.run(["pgrep", "-f", f"zellij.*{session}"], capture_output=True, text=True).stdout.split()
for pid in set(left):
    try:
        os.kill(int(pid), 15)
    except OSError:
        pass
shutil.rmtree(tmp, True)
