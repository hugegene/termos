<!-- Generated from termos's command definitions: edit the help text in crates/tos/src, then run
     TOS_UPDATE_DOCS=1 cargo test -p tos --bin tos cli_docs -->

# `tos chief`

Hand work to Claude tabs: its poller opens one for each pull request that needs you, and for each issue in your queue of tasks, one at a time in each repository (it was prbot). A Python script inside tos; needs Python 3.9 or newer

```
tos chief [ARGS]...
```

## Arguments

| Argument | |
|---|---|
| `[ARGS]...` | One of its commands and that command's arguments, passed on as they are. |

## Examples

```sh
tos chief init                 # write ~/.config/termos/chief.env; then set REPO_DIRS in it
tos chief check                # what's installed and set up, and a test notification
tos chief start                # the poller, in a tab of the session you're in
tos chief ls                   # the tabs it opened, and what's waiting
tos chief new-job review 487   # open a tab by hand
tos chief --help               # every command; the guide is docs/chief.md in the repository
```

See also: [all commands](README.md) · [the overview](../cli.md)
