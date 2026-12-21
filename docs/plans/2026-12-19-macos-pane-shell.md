# On macOS, panes start `$SHELL` as an interactive shell, not a login shell

## Decision

On macOS, a pane started without a command now runs **`$SHELL`** (else `/bin/zsh`) with no arguments. Until
now it ran **`$SHELL -l`**, a login shell. That is what tos already does on Linux, and what zellij does. The
shell is still interactive, so it reads `~/.zshrc` (zsh) or `~/.bashrc` (bash). It no longer reads
`~/.zprofile`, `~/.zlogin` or `~/.bash_profile`, or the system's `/etc/zprofile`.

tos still starts the shell itself (`os::default_shell` returns `Some`), so it still doesn't go through
`/usr/bin/login`. The reasons for that, from the [macOS support plan](2026-11-09-macos-support.md), still hold:
the pane's process must be the shell, so tos can read its folder and tell it apart from a command.

## Why: a Python environment from `~/.zshrc` wasn't active in tos panes

Reported by the user on 2026-12-19: on a Mac, in tos running inside iTerm2, the Python environment that
`~/.zshrc` activates wasn't active in tos panes. It was active in iTerm2's own tabs.

The cause below is from how macOS and conda are documented to behave. It was **not measured on the user's
Mac**; the end-to-end test added with this change checks the `path_helper` part on CI's Mac.

```
 ┌──────────────────────────────┐
 │ iTerm2 tab (fresh login zsh) │  ~/.zshrc: conda activate base
 │ PATH=/opt/miniconda3/bin:    │  CONDA_SHLVL=1  CONDA_PREFIX=/opt/miniconda3
 │      /usr/bin:/bin:...       │
 └──────────────┬───────────────┘
                │ 1. `tos` starts the session's server, which copies this environment
                ▼
 ┌──────────────────────────────┐
 │ tos server                   │
 └──────────────┬───────────────┘
                │ 2. new pane: before this change `zsh -l`, same environment
                ▼
 ┌────────────────────────────────────────────────────────────────────────┐
 │ pane's zsh                                                             │
 │ 3. /etc/zprofile (login shells only) runs /usr/libexec/path_helper,    │
 │    which moves the system folders to the front:                        │
 │      PATH=/usr/local/bin:/usr/bin:/bin:...:/opt/miniconda3/bin         │
 │ 4. ~/.zshrc: `conda activate base` sees CONDA_SHLVL=1 for the same     │
 │    environment, so it only "reactivates", which leaves the folder      │
 │    where it is, behind /usr/bin                                        │
 │ 5. `python` finds the system's Python                                  │
 └────────────────────────────────────────────────────────────────────────┘
```

Step by step, with the change: in step 2 the pane runs `zsh`, so step 3 doesn't happen. The pane keeps
iTerm2's `PATH`, with `/opt/miniconda3/bin` first, and `~/.zshrc` still runs in step 4.

iTerm2's own tabs never had the problem because each starts from launchd's clean environment, with no
`CONDA_*` variables, so the activation in `~/.zshrc` is a fresh one and puts its folder first. tmux on macOS
has the same problem as tos had, because it also starts login shells.

The same happens to any setup that skips activating when the environment variables say it's already active,
for example `[[ -z $VIRTUAL_ENV ]] && source ~/venv/bin/activate`.

## Options considered

1. **Interactive shell, not a login shell (chosen).** The pane keeps the environment it inherits, `PATH`
   order included, and still reads `~/.zshrc`. It's how tos works on Linux and how zellij works on macOS.
   A side effect: bash users on macOS now get `~/.bashrc` in panes, as on Linux.
2. **Keep the login shell, and remove variables such as `CONDA_SHLVL`, `CONDA_PREFIX` and `VIRTUAL_ENV`**
   from the server's environment, so `~/.zshrc` activates afresh. Rejected: it only covers the tools tos
   knows about, and it changes the user's environment behind their back.
3. **Keep the login shell, and tell users to change `~/.zshrc`** (for conda,
   `conda deactivate 2>/dev/null; conda activate <env>`). Rejected as the fix: the same `~/.zshrc` works in
   iTerm2, so tos would be the odd one out. It stays a workaround for an older tos.

## What changes for users (trade-offs)

- `~/.zprofile`, `~/.zlogin` and `~/.bash_profile` aren't read again in each pane. What they export is
  already in the environment panes inherit from the terminal where `tos` started the session. After editing
  one of them, start a new session (`tos kill`, then `tos`) to pick the change up.
- If a session's server starts from an environment that isn't a login shell's, for example a command run by
  `ssh host '<command>'`, panes don't get what `~/.zprofile` sets, such as Homebrew's `brew shellenv`. This
  is an **estimate** of how rare that is: `tos` itself is on `PATH` only through `~/.zshrc` for most users,
  so such a command finds it only by its full path. If it turns out to matter, a `shell` setting in the
  config could choose the program and its arguments.

## Steps

- [x] `crates/tos/src/os/macos.rs`: `default_shell` returns `[$SHELL]` instead of `[$SHELL, "-l"]`.
- [x] The e2e tests' comment on `SHELL=/bin/dash` no longer says tos starts login shells on macOS.
- [x] New e2e test `pane_shell_keeps_the_inherited_path_order` (macOS only): a pane started with
  `SHELL=/bin/zsh` and a folder first in `PATH` still has that folder first. With `zsh -l`, `/etc/zprofile`
  moves it behind the system folders, so the test fails without this change.
- [x] A note in the [macOS support plan](2026-11-09-macos-support.md), whose shell item described `$SHELL -l`.
- [x] CI's macOS job passes the new test (2026-12-21, run 50706185757 on `b98eb99`:
  `test pane_shell_keeps_the_inherited_path_order ... ok`).
- [x] Released in 0.4.17 (tag `v0.4.17`, 2026-12-21).
- [ ] The user checks the Python environment in a new session on their Mac.
