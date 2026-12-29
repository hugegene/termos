<!-- Generated from termos's command definitions: edit the help text in crates/tos/src, then run
     TOS_UPDATE_DOCS=1 cargo test -p tos --bin tos cli_docs -->

# `tos restart`

End a session and start it again, restoring its layout: moves it to a newly installed tos

```
tos restart [OPTIONS] [NAME]
```

## Arguments

| Argument | |
|---|---|
| `[NAME]` | Session name (default: the session you're in, else "main"). |

## Options

| Option | |
|---|---|
| `-s, --session <SESSION>` | Session name (default: the session you're in, else "main"). |
| `-a, --all` | Every running session. |
| `-f, --force-run-commands` | Run the commands that were running instead of typing them and waiting for Enter. |
| `-y, --yes` | Don't ask first. |

## Examples

```sh
tos restart                # the session you're in, after `tos update`
tos restart -y --all       # every running session, without asking
tos restart -f work        # "work", running its commands again
```

A session keeps running the tos that started it. `tos restart` ends it, as `tos kill` does, and starts it again from the tos you typed. Each terminal attached to the session comes back to it by itself, as that tos too: no detach, and nothing to type in the outer shell. The programs in its panes end; their tabs, panes, folders and commands are restored, as `tos attach` restores them. Where `tos claude` was running, its conversation opens again by itself, and the poller of `tos chief` starts again. Any other command is typed at the prompt and waits for Enter, unless you restart with -f.

A terminal attached with a tos older than 0.4.23 doesn't come back by itself: it shows "[session NAME ended]", and `tos attach NAME` there attaches to the restarted session.

See also: [all commands](README.md) · [the overview](../cli.md)
