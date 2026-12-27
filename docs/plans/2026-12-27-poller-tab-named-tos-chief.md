# Plan: the poller's tab is named `tos-chief`, not `poller`

Written 2026-12-27, for the issue "Name the poller's tab `tos-chief` instead of `poller`".

## Decision

`tos chief start` names the tab that runs `tos chief poll` **`tos-chief`**. Two things the issue left open are
decided here, each the smallest choice that keeps things working; both are the user's to overrule.

1. **A poller already running in a tab named `poller`** (started by tos 0.4.22 or older, then `tos update`) is
   still found. `tos chief stop` closes that tab as before. `tos chief start` finds the poller running, starts
   no second one, and gives the tab the name `tos-chief`.
2. **Only the tab's name changes.** The loop is still "the poller": the printed lines (`poller started in tos
   session 'main'`, `poller stopped`), the file `poller.lock` and the function names stay.

## Example

`tos chief start` is typed in the session `main`, which has one tab, `home`; later a review is requested on pull
request 487.

```
 ┌───────────────────────┐ 1. tos -s main action new-tab     ┌────────────────────────────────┐
 │ tos chief start       │    -n tos-chief -- tos chief poll │ session "main"                 │
 │ (chief.py, cmd_start) │ ────────────────────────────────▶ │  tab home                      │
 └───────────────────────┘                                   │  tab tos-chief: tos chief poll │
 ┌───────────────────────┐ 2. tos -s main action list-tabs   │  tab rev-487: claude           │
 │ tos chief stop        │ ────────────────────────────────▶ │                                │
 │ (chief.py, cmd_stop)  │ 3. the tab named tos-chief (or    │                                │
 │                       │    poller), with the poller in it │                                │
 │                       │ ◀──────────────────────────────── │                                │
 │                       │ 4. close-tab-by-id                │                                │
 │                       │ ────────────────────────────────▶ └────────────────────────────────┘
 └───────────────────────┘
```

## Options considered

- **Look only for `tos-chief`.** Simplest, but after `tos update` a running poller in a `poller` tab would not
  be found: `tos chief stop` would say "poller not running", and `tos chief start` would stop with "a poller is
  already running, but not in a tab". Rejected.
- **Look for both names, and rename the old tab on `start`** (chosen). One more name in `poller_tabs`, one
  `rename-tab-by-id`.
- **Rename the loop everywhere** ("poller" to "chief" in messages, `poller.lock`, the docs). Not asked for.

## Steps

1. `crates/tos/chief/chief.py`: `POLLER_TAB = "tos-chief"`, `OLD_POLLER_TABS = ("poller",)`; `poller_tabs`
   looks for both; `cmd_start` opens the tab with the new name and renames a running poller's old tab.
2. `crates/tos/chief/tests/test_chief.py`: the tab's name in the tests, and a test for the old name.
3. `scripts/demo/chief.py` finds the tab by its new name; `docs/images/chief-demo.gif` is recorded again.
4. `docs/chief.md`: the tab's name in the text and the diagrams.

Older plans and findings keep the name `poller`: they record how it was.
