# Finding: what moving prbot into termos has to change (2026-12-27)

## Question

The user wants prbot shipped with termos, perhaps renamed "tos-chief". (prbot is the Python script in
`~/prbot`, public as `hugegene/prbot`, that searches GitHub every 60 seconds and opens a Claude tab for each
pull request that needs you.) The [plan](../plans/2026-12-27-chief-in-termos.md) depends on:

1. **How does a file other than the `tos` program reach a user's machine?** Decides whether the script
   travels inside the program or beside it.
2. **What does prbot keep beside its own script?** Those files need a new home once the script is installed
   by `tos`.
3. **How do prbot's tests find the script?** Decides how much of them has to change.
4. **What is in the prbot repository?** Decides how to bring it over.

## Method

Machine: Ubuntu, Linux 6.8.0-155; Python 3.12.3; `tos 0.4.21 (extension API 2)`; prbot at commit `824287e`
(2026-11-18).

```sh
cat scripts/package.sh; sed -n 140,190p scripts/install.sh; grep -n install.sh crates/tos/src/update.rs
grep -rn -E "include_str!" crates/tos/src; grep -n NVIM_INIT -A8 crates/tos/src/server/editor.rs
grep -n -E "pub fn (data_dir|config_dir|state_dir)" -A6 crates/tos/src/paths.rs
cd ~/prbot && git status --short; git log --oneline | wc -l; git ls-files | xargs ls -la; cat .gitignore
grep -n "HERE" prbot.py; sed -n 30,120p tests/test_prbot.py; grep -n "bin" tests/test_prbot.py
grep -rn -i prbot README.md site/index.html docs/cli.md        # in termos
(flock -n 9 && echo free || echo held) 9<~/prbot/poller.lock
```

## Results

### 1. What a release carries

- `scripts/package.sh`: the tarball holds `tos`, `LICENSE`, `THIRD_PARTY_NOTICES.md` and `README.md`.
- `scripts/install.sh` copies one file out of it: `set -- "$tmp"/tos-*/tos`, then
  `cp "$new" "$dest/.tos.new.$$"` into `~/.local/share/termos/versions/<version>/`.
- `tos update` runs `install.sh` again (`crates/tos/src/update.rs`, lines 193–194).
- One file already travels inside the program: `const NVIM_INIT: &str = include_str!("../../nvim/init.lua");`
  (`crates/tos/src/server/editor.rs`). `nvim_init()` writes it to `data_dir()/nvim/init.lua` when the file
  there is missing or different.
- `paths.rs`: `data_dir()` is `~/.local/share/termos`, `config_dir()` is `~/.config/termos`, `state_dir()`
  is `~/.local/state/termos` (`TOS_STATE_DIR` overrides it).

### 2. What prbot keeps in its own folder (`HERE`)

| File | Written by | Kind |
|---|---|---|
| `config.env` | you | settings |
| `state.json`, `worktrees.json` (+ `.lock`, `.tmp`) | the poller and the tabs | state |
| `prbot.log` | the poller | log |
| `started` | `start` | state: which multiplexer and session |
| `poller.lock` | the poller | lock |
| `bin/start`, `stop`, `prbot`, `new-job`, `pr-threads`, `run-claude` | in git | 3-line wrappers that run `prbot.py` |

Also outside it: `~/.cache/prbot/` (Claude's settings file for the tabs, and marks for tabs that are closing).

`HERE` is also written into what other programs run: the tab's command (`bin/run-claude`), the poller's
command (`prbot.py poll`), Claude's hooks (`python3 HERE/prbot.py hook …`), the allowed commands
(`HERE/bin/pr-threads`, `HERE/bin/prbot done`) and each first message (`{prbot}/bin/prbot done`).

### 3. The tests

`tests/test_prbot.py` (675 lines) copies `prbot.py` and `bin/` into a temporary folder, writes a `config.env`
there, and loads that copy as a module or runs it. The rounds on a real multiplexer replace
`bin/run-claude` with a stand-in for Claude.

### 4. The repository

- 6 commits, nothing uncommitted. MIT, same owner as termos.
- Tracked: `prbot.py` (67,729 bytes), `tests/test_prbot.py` (32,637), `README.md` (19,169),
  `config.example.env` (3,623), `docs/demo.gif` (1,147,342), `LICENSE`, six `bin/` wrappers.
- "prbot" appears 77 times in `prbot.py`, 71 in the tests, 45 in the README.
- termos names prbot in `README.md` (4 lines), `site/index.html` (8 lines) and `docs/cli.md` (2 lines).
- No poller was running during this check (`poller.lock` was free). `started` says `tos`, session `main`.
- The user's own `config.env` replaces one message (`MESSAGE_REVIEW`) and doesn't use `{prbot}`.

### 5. Tests, before and after the move

```sh
# before: untouched prbot
cd ~/prbot && env -u TOS_SESSION -u TOS_PANE_ID python3 -m unittest discover -s tests
# after: the copy in termos
env -u TOS_SESSION -u TOS_PANE_ID python3 -m unittest discover -s crates/tos/chief/tests
env -u TOS_SESSION -u TOS_PANE_ID cargo test --offline --workspace
```

| | Ran | Failed |
|---|---|---|
| prbot's tests, untouched | 35 | 6 results, all in the class `Zellij` (5 tests; one fails twice) |
| chief's tests | 41 (the same 35, and 6 new) | the same 6, all in the class `Zellij` |
| chief's tests without the zellij rounds, with `target/debug/tos` first on `PATH` | 36 | 0 |
| `cargo test --workspace` | 185 + 2 (`tests/chief.rs`) + 55 (`tests/e2e.rs`) in `tos`; 132 + 45 + 42 in the other crates | 0 |

The zellij failure, the same before and after (zellij 0.46.1, installed as a snap):

```
File ".../tests/test_prbot.py", line 484, in test_a_round
    with open(f"/proc/{pid}/environ", "rb") as f:
FileNotFoundError: [Errno 2] No such file or directory: '/proc/None/environ'
```

The test asks for the poller's process, and there is none: zellij opened the tab and didn't run its command.

By hand, with `target/debug/tos`, throwaway folders (`XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`,
`TOS_STATE_DIR`, `TOS_SOCKET_DIR`) and stand-ins for `gh` and `claude`:

```
$ tos chief start
poller started in tos session 'chieftry' (MUX=tos in chief.env; SESSION=chieftry in chief.env)
$ tos -s chieftry action list-panes -j -c -s -t      # tab, command
2 '/home/…/target/debug/tos chief poll'
3 '/home/…/target/debug/tos chief run review acme/widgets 487'
# what Claude's stand-in was given, last argument:
Review PR #487. Wait for me before posting anything to GitHub. When I say "close the tab", run tos chief
done after everything else I asked for in that message (such as posting) has succeeded.
$ TOS_PANE_ID=… TOS_SESSION=chieftry TOS_CHIEF_TAB=rev-487 tos chief done
Closing this tab in 1s. Type anything to keep it open.
$ tos chief stop
poller stopped. Open Claude tabs keep running; to end everything: tos kill-session chieftry
```

## Conclusions

1. **The script should travel inside the `tos` program,** the way the Neovim config does. The installer and
   `tos update` copy only `tos`, so a file beside it would need both changed; a file inside it needs neither.
2. **Settings, state and logs need homes outside the script's folder:** `config_dir()` and `state_dir()`.
   Everything that names `HERE/bin/…` has to name a command instead, `tos chief …`.
3. **The tests can keep their shape** if the script still works when run from its own folder with
   `config.env` beside it. So the new homes should come from variables that `tos` sets, with the old layout
   as the fallback when they aren't set.
4. **A plain copy is enough.** Six commits of history stay in `hugegene/prbot`; the copy records `824287e`.

5. **The move broke nothing that worked.** The zellij rounds fail the same way in untouched prbot.

**Still unknown:** whether the rounds on a real `tos` session pass on GitHub's runners (they have only been
run on this machine), and why zellij doesn't run a tab's command in these tests here.
