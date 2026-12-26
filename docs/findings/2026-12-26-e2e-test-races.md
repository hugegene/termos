# Two end-to-end tests lose a race now and then: `csv_grid_editing` and `update_does_nothing_when_already_the_newest`

**Date:** 2026-12-26 · **Related:**
[the docs pane and the agent launchers](../plans/2026-11-17-agent-plan-pane.md) (the release of tos 0.4.21, which
this held up), [the plan that fixes both tests](../plans/2026-12-26-e2e-test-races.md)

This has three parts, in the order they were found: the first failure, the second failure, and then
"Reproductions", where both causes were made to happen here and both fixes were tried.

## Question

The user said "yes" to releasing tos 0.4.21, which carries the new default starting instructions for agents
(commit `34390c7`). Before the tag was pushed, the CI run for that commit turned out to have failed, in the
end-to-end test `csv_grid_editing`.

**The decision that depends on it:** does the failure come from commit `34390c7`, so that the release has to
wait, or from something else?

After the release, the CI run for the version commit `0900b17` on `main` failed too, in a different end-to-end
test, `update_does_nothing_when_already_the_newest`. The same question, for the release that was already out:
is tos 0.4.21 at fault? That failure is under "The second failure" at the end.

## Method

- **Machine:** Linux 6.8.0-155-generic, 16 processors, `rustc 1.99.1 (58cf8f9c3 2026-10-13)`. The source is
  commit `34390c7` (tos 0.4.20 plus the new starting instructions).
- **CI:** GitHub Actions, the workflow `CI` (`.github/workflows/ci.yml`), job `check` on `ubuntu-latest`. The
  run is `51943281568`.

1. What failed in CI:
   ```sh
   export GH_TOKEN=$(gh auth token --user hugegene)
   gh run view 51943281568 --repo hugegene/termos --log-failed
   ```
2. What the screen shows at the test's wait. A temporary change to `crates/tos/tests/e2e.rs`, removed again
   after the run, printed the screen once `● unsaved` is on it:
   ```rust
   s.send(b"jle\x7f5\r");
   let t = s.wait_for("● unsaved");
   eprintln!("DEBUG the screen already contains \"saved \": {}", t.contains("saved "));
   for l in t.lines().filter(|l| l.contains("saved")) { eprintln!("DEBUG line: {l:?}"); }
   ```
   ```sh
   env -u TOS_SESSION -u TOS_PANE_ID cargo test --offline -p tos --test e2e -- csv_grid_editing --nocapture
   ```
3. The same commit again, in CI and here:
   ```sh
   gh run rerun 51943281568 --repo hugegene/termos --failed
   env -u TOS_SESSION -u TOS_PANE_ID cargo test --offline --workspace
   ```
4. How often the job has failed before: for each failed run among the last 40 of the workflow `CI`,
   ```sh
   gh run view <id> --repo hugegene/termos --json headSha,createdAt,jobs
   ```

## Results

**1. The failure in CI** (job `check`, step `cargo test --workspace`). The other 54 end-to-end tests passed, and
so did the job `macos`, which runs the same test.

```
test csv_grid_editing ... FAILED

---- csv_grid_editing stdout ----

thread 'csv_grid_editing' (9347) panicked at crates/tos/tests/e2e.rs:2054:5:
assertion `left == right` failed
  left: "name,qty\napple,3\npear,10\n"
 right: "name,qty\napple,5\nkiwi,\npear,10\n"

test result: FAILED. 54 passed; 1 failed; 3 ignored; 0 measured; 0 filtered out; finished in 14.63s
```

`left` is what the test read from `data.csv`: the file as the test first wrote it, with neither edit.

**The test's lines** (`crates/tos/tests/e2e.rs`, 2046 to 2054) and the helper they use:

```rust
    // Change apple's qty from 3 to 5.
    s.send(b"jle\x7f5\r");
    s.wait_for("● unsaved");
    // Add a row under apple and name it kiwi.
    s.send(b"a0ekiwi\r");
    // Ctrl+s saves: tos hands it to the grid instead of starting scroll mode. Ctrl+e closes.
    s.send(b"\x13");
    s.wait_for("saved ");
    assert_eq!(fs::read_to_string(files.join("data.csv")).unwrap(), "name,qty\napple,5\nkiwi,\npear,10\n");
```

```rust
        self.tx.send(Msg::Input(bytes.to_vec().into())).unwrap();   // the end of `send`
        sleep(Duration::from_millis(80));
```

**2. The screen at the wait,** before `Ctrl+s` is sent:

```
DEBUG the screen already contains "saved ": true
DEBUG line: "┌ /tmp/.tmp4vkWBj/sheet ──────────┐┌ ▦ data.csv ──────────────────────── row 1/2 · col 2 ● unsaved ┐"
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.85s
```

**3. The same commit again.** In CI, the second attempt of run `51943281568` passed: `check`, `macos` and
`licenses` all `success`. Here, `cargo test --workspace` passed twice (once at `34390c7`, once with the version
set to 0.4.21):

```
test result: ok. 55 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 6.59s
```

**4. Earlier failures.** Six of the 39 runs before this one failed, none of them in the job `check`:

```
2026-12-24T01:18:18Z e9f363a macos=cancelled
2026-12-23T13:18:04Z 897262c macos=cancelled
2026-12-23T12:30:52Z 15b8b8d macos=cancelled
2026-12-21T08:39:36Z 7a4f1a0 macos=cancelled
2026-12-14T08:23:25Z fd96b7c macos=failure
2026-11-23T15:59:16Z c46689b macos=failure
```

## Conclusions

- **The wait for `saved ` waits for nothing.** The test means the grid's message `saved <path>`. But the frame's
  title already reads `● unsaved ┐`, and `unsaved ` ends in `saved `. So `wait_for("saved ")` returns at once,
  and the test reads `data.csv` 80 milliseconds after it sent `Ctrl+s`: the pause at the end of `send`.

```
 ┌───────────────────────────┐ (1) keys: a0ekiwi, Enter, then Ctrl+s  ┌───────────────────────────────┐
 │ the test csv_grid_editing │───────────────────────────────────────▶│ tos (client, server and grid) │
 │                           │                                        │                               │
 │ (2) waits 80 milliseconds │                                        │ (3) adds the row, then saves  │
 │     and no longer: the    │                                        └───────────────┬───────────────┘
 │     screen already holds  │                                                        │ (4) writes
 │     "● unsaved ┐"         │                                                        ▼
 │                           │ (5) reads the file                     ┌───────────────────────────────┐
 │                           │───────────────────────────────────────▶│ data.csv                      │
 └───────────────────────────┘                                        └───────────────────────────────┘

 The test passes when (4) comes before (5). On a slow machine (5) comes first, and the test reads the old file.
```

- **The failure does not come from commit `34390c7`.** That commit changes a text constant, a test of
  `tos claude` and two documents; none of it runs in this test. The same commit passed on the second attempt
  in CI, and twice here. So the release of tos 0.4.21 went ahead.
- **That step (5) came before step (4) in CI is an inference,** not a measurement: the test doesn't print the
  screen when the comparison fails. It fits what was read (the untouched file) and that the next attempt
  passed. "Reproductions" below makes the same failure happen here.
- **It is rare so far:** the first failure of the job `check` in the last 40 runs. The six earlier failures
  were all in the job `macos`: four cancelled for want of a runner, two failed; which tests those two failed
  in was not looked at.
- **The fix** (not made when this was written; tried under "Reproductions"): wait for the save itself. The mark `● unsaved` leaves the title when the grid has
  saved, so:

  ```rust
  s.wait_until("the grid's saved message", |t| t.contains("saved ") && !t.contains("● unsaved"));
  ```

- **Still unknown:** whether other tests wait on text that is already on the screen. Only this one was read.

## The second failure: `update_does_nothing_when_already_the_newest`

### Method

```sh
export GH_TOKEN=$(gh auth token --user hugegene)
gh api repos/hugegene/termos/actions/runs/51944180515/jobs     # the run for 0900b17 on main; job check is 160601315808
gh api repos/hugegene/termos/actions/jobs/160601315808/logs
# how long the end-to-end tests took in the job check, for five runs:
gh api repos/hugegene/termos/actions/jobs/<id>/logs | grep "^test result" | sed -n 5p
```

### Results

**The failure** (job `check`, run `51944180515`, commit `0900b17` on `main`):

```
test update_does_nothing_when_already_the_newest ... FAILED

thread 'update_does_nothing_when_already_the_newest' (10547) panicked at crates/tos/tests/e2e.rs:2351:10:
called `Result::unwrap()` on an `Err` value: Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }

test result: FAILED. 54 passed; 1 failed; 3 ignored; 0 measured; 0 filtered out; finished in 14.43s
```

**Line 2351** is the `unwrap` after `.output()` in `run_update`, which starts the copy of `tos` that
`install_like_the_installer` made a moment before:

```rust
    fs::copy(TOS, installed.join("tos")).unwrap();                       // install_like_the_installer
    …
    Command::new(exe).arg("update") … .output().unwrap()                 // run_update, line 2351
```

**The same commit passed elsewhere.** The tag `v0.4.21` is the same commit `0900b17`; its own CI run,
`51944183392`, passed in all three jobs. The second attempt of run `51944180515`
(`gh run rerun 51944180515 --repo hugegene/termos --failed`) passed too. Here, `cargo test --workspace` passed
with the version at 0.4.21.

**How long the end-to-end tests took in the job `check`:**

```
51944183392 check=success : test result: ok. 55 passed; … finished in 14.69s    (0900b17, the tag)
51943281568 check=success : test result: ok. 55 passed; … finished in 14.59s    (34390c7, second attempt)
51483288852 check=success : test result: ok. 55 passed; … finished in 14.03s    (b90528c, 2026-12-24)
51481123704 check=success : test result: ok. 55 passed; … finished in 14.55s    (e9f363a, 2026-12-24)
51477391731 check=success : test result: ok. 55 passed; … finished in 14.02s    (c51e16a, 2026-12-24)
```

The two failed attempts took 14.63 and 14.43 seconds.

### Conclusions

- **tos 0.4.21 is not at fault.** The error comes from the system refusing to start a program file, before any
  of `tos update` runs, and the same commit passed in the tag's CI run and here. This test talks to a stand-in
  for GitHub on `127.0.0.1`, so the release being published at the same time could not have reached it.
- **Why the system refused** was an inference when this was written; "Reproductions" below measures it. Linux answers "Text file busy" when a program file
  is started while some process still has it open for writing. The test binary runs its tests on many threads.
  While one thread copies `tos`, another test's thread can start a child process, and that child holds a copy
  of the open, writable file until it becomes its own program. If the first test starts its copy of `tos` in
  that moment, it gets this error.

```
 ┌──────────────────────────────────────────────┐
 │ the test binary e2e (one process)            │
 │                                              │ (1) fs::copy: opens it for writing,   ┌─────────────────────────┐
 │  thread of update_does_nothing_…  ───────────┼──────────────────────────────────────▶│ <root>/data/termos/     │
 │                                              │     writes, closes                    │ versions/0.4.21/tos     │
 │  thread of another test  ───┐                │                                       │ (the copy of tos)       │
 └─────────────────────────────┼────────────────┘                                       └─────────────────────────┘
                               │ (2) starts a child process while (1) is still writing        ▲            ▲
                               ▼                                                               │            │
                  ┌─────────────────────────────┐ (3) still holds the copy open for writing,   │            │
                  │ the other test's child,     │─────until it turns into its own program──────┘            │
                  │ not yet its own program     │                                                           │
                  └─────────────────────────────┘                                                           │
                                                                                                            │
 (4) the first thread starts the copy of tos while (3) holds: the system answers "Text file busy" ──────────┘
```

- **The runners were not slower today:** the end-to-end tests took 14.4 to 14.7 seconds in the failed and the
  passing attempts alike, and 14.0 to 14.6 seconds on 2026-12-24. So two rare races on one day looks like
  chance (an **estimate**; two failures are too few to say more).
- **The other tests that copy `tos` and start the copy** (`install_like_the_installer` has three callers, and
  the tests of a replaced program file make their own copies) can fail the same way.
- **A fix, not made yet** (an **estimate** of what works, to be tried): start the copy again when the error is
  `ExecutableFileBusy`, a few times with a short pause, in the helpers that start a copied `tos`. The plan
  chose another one, after "Reproductions": copy with the command `cp`.

## Reproductions

**Question:** are the two causes above the real ones, and do the fixes hold? The plan's choice of fix depends
on it. Same machine as above; the source is commit `0900b17` (tos 0.4.21).

### Method

**The first test.** A temporary line in `crates/tos/src/server/finder/grid.rs`, removed again afterwards, made
the grid's save 300 milliseconds slower, just before `match self.save()`:

```rust
                std::thread::sleep(std::time::Duration::from_millis(300)); // TEMPORARY: a slow save
```

```sh
env -u TOS_SESSION -u TOS_PANE_ID cargo test --offline -p tos --test e2e -- csv_grid_editing
```

run with the test as committed, then with its wait changed to
`s.wait_until("the grid's saved message", |t| t.contains("saved ") && !t.contains("● unsaved"))`.

**The second test.** A program of its own, `busy.rs`, does what the test binary does: one thread writes a
program file and starts it, while eight other threads start child processes (`true`) without a pause.

```rust
//! Does starting a just-copied program fail with "Text file busy" when other threads start child processes?
//! usage: busy <std|cp|script> <program to copy> <work folder> <rounds> <forking threads> [pause ms]
use std::process::{Command, Stdio};
use std::{env, fs, thread};

fn main() {
    let a: Vec<String> = env::args().collect();
    let (mode, src, dir) = (a[1].as_str(), a[2].as_str(), a[3].as_str());
    let (rounds, forkers): (usize, usize) = (a[4].parse().unwrap(), a[5].parse().unwrap());
    for _ in 0..forkers {
        thread::spawn(|| loop {
            let _ = Command::new("true").stdout(Stdio::null()).status();
        });
    }
    let dst = format!("{dir}/copy-of-tos");
    let (mut busy, mut other) = (0, 0);
    for _ in 0..rounds {
        let _ = fs::remove_file(&dst);
        match mode {
            "std" => {
                fs::copy(src, &dst).unwrap();
            }
            // A small script written by this process, as the tests write their stand-in programs.
            "script" => {
                use std::os::unix::fs::PermissionsExt;
                fs::write(&dst, "#!/bin/sh\nexit 0\n").unwrap();
                fs::set_permissions(&dst, fs::Permissions::from_mode(0o755)).unwrap();
            }
            _ => assert!(Command::new("cp").arg(src).arg(&dst).status().unwrap().success()),
        }
        // An optional pause between writing the program and starting it, in milliseconds.
        if let Some(ms) = a.get(6) {
            thread::sleep(std::time::Duration::from_millis(ms.parse().unwrap()));
        }
        match Command::new(&dst).arg("--version").stdout(Stdio::null()).status() {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => busy += 1,
            Err(e) => {
                other += 1;
                eprintln!("{e}");
            }
        }
    }
    println!("{mode}: {rounds} rounds, {forkers} forking threads: {busy} \"Text file busy\", {other} other errors");
}
```

```sh
rustc -O --edition 2021 busy.rs -o busy
./busy std    target/debug/tos <folder> 60 8      # copy tos (162,524,184 bytes) with fs::copy, start the copy
./busy cp     target/debug/tos <folder> 60 8      # the same, copied by the command cp
./busy script unused <folder> 3000 8              # write a two-line script with fs::write, start it
./busy script unused <folder> 1500 8 1            # the same, 1 millisecond between writing and starting (also 5, 20)
./busy std    target/debug/tos <folder> 60 8 5    # fs::copy, 5 milliseconds between copying and starting
```

`<folder>` was on `ext4`.

### Results

**The first test, with the slow save.** As committed:

```
test csv_grid_editing ... FAILED
thread 'csv_grid_editing' (712056) panicked at crates/tos/tests/e2e.rs:2054:5:
  left: "name,qty\napple,3\npear,10\n"
 right: "name,qty\napple,5\nkiwi,\npear,10\n"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 57 filtered out; finished in 1.00s
```

With the wait changed, still with the slow save, and then with `grid.rs` restored:

```
test csv_grid_editing ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 1.10s
test csv_grid_editing ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.86s
```

**The second test.** Each line is one run:

```
std: 60 rounds, 8 forking threads: 45 "Text file busy", 0 other errors
cp: 60 rounds, 8 forking threads: 0 "Text file busy", 0 other errors
std: 60 rounds, 8 forking threads: 51 "Text file busy", 0 other errors
cp: 60 rounds, 8 forking threads: 0 "Text file busy", 0 other errors

script: 3000 rounds, 8 forking threads: 416 "Text file busy", 0 other errors
script: 3000 rounds, 8 forking threads: 439 "Text file busy", 0 other errors

pause  1 ms: script: 1500 rounds, 8 forking threads: 0 "Text file busy", 0 other errors
pause  5 ms: script: 1500 rounds, 8 forking threads: 0 "Text file busy", 0 other errors
pause 20 ms: script: 1500 rounds, 8 forking threads: 0 "Text file busy", 0 other errors
std copy of tos, pause 5 ms: std: 60 rounds, 8 forking threads: 0 "Text file busy", 0 other errors
```

**After both fixes** (`copy_program` for the three copies of `tos`, and the changed wait), on this machine:

```
test result: ok. 55 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 6.61s
```

### Conclusions

- **The first cause is confirmed.** A slower save alone makes the committed test fail at the same line with
  the same two texts as in CI. The changed wait passes with the slow save and with the real one.
- **The second cause is confirmed.** A program that this process wrote and starts at once fails with "Text
  file busy" while other threads start child processes: 96 of 120 rounds for a copy of `tos`. Copied by `cp`,
  0 of 120.
- **It needs the start to follow the write closely.** With 1 millisecond between them there were no failures
  here (0 of 1,500 for the script; 0 of 60 for the copy with 5 milliseconds). The failing test starts its copy
  right after making it; the pause that is enough on a CI runner with fewer processors was not measured.
- **Small scripts are open to it too:** 855 of 6,000 rounds when started at once. The tests write several
  stand-in scripts with `fs::write`, but start them later (after starting a session, or through `tos`), and
  none has failed in CI. They are left as they are; the plan says what to do if one fails.
- **Still unknown:** how often either test fails in CI (today's two failures are the only ones of the job
  `check` in the last 42 runs of the workflow `CI`), and whether the two macOS failures of 2026-11-23 and
  2026-12-14 were of this kind.
