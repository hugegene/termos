//! `tos chief`, as someone who installed `tos` runs it: the script comes out of the program, reads its settings
//! and keeps its state where `tos` says, and its poller's tab runs `tos chief poll`.
//!
//! The script's own tests are `crates/tos/chief/tests/test_chief.py`. Everything here uses throwaway folders
//! and a throwaway session, and GitHub's address is a closed port. Skipped where there's no `python3`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};
use std::thread::sleep;
use std::time::{Duration, Instant};

const TOS: &str = env!("CARGO_BIN_EXE_tos");

fn has_python() -> bool {
    Command::new("python3").arg("--version").output().is_ok_and(|out| out.status.success())
}

/// Gives `cmd` every folder `tos` uses inside `home`, and nothing of the pane these tests may run in: not `tos`'s
/// variables, and not the ones a tab that `tos chief` opened has, which name the user's own settings and state.
/// Shells in panes are `sh`, whatever the user's is.
fn isolate<'a>(cmd: &'a mut Command, home: &Path, sockets: &Path) -> &'a mut Command {
    let path = std::env::var("PATH").unwrap_or_default();
    cmd.env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("TOS_STATE_DIR", home.join("state/termos"))
        .env("TOS_SOCKET_DIR", sockets)
        .env("TOS_CHIEF_GITHUB_API", "http://127.0.0.1:9")
        .env("SHELL", "/bin/sh")
        .env("PATH", format!("{}:{path}", home.join("bin").display()));
    for name in ["TOS_SESSION", "TOS_PANE_ID", "TOS_CHIEF_TAB", "TOS_CHIEF_TOS", "TOS_CHIEF_CONFIG", "TOS_CHIEF_STATE"]
    {
        cmd.env_remove(name);
    }
    cmd
}

/// `tos ARGS`, isolated in `home`.
fn tos(home: &Path, sockets: &Path, args: &[&str]) -> Output {
    isolate(&mut Command::new(TOS), home, sockets).args(args).output().expect("running tos")
}

fn text(out: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

#[test]
fn init_writes_the_settings_file_from_the_example_inside_tos() {
    if !has_python() {
        eprintln!("skipped: no python3");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let sockets = home.path().join("sockets");
    let out = tos(home.path(), &sockets, &["chief", "init"]);
    assert!(out.status.success(), "{}", text(&out));
    let settings = home.path().join("config/termos/chief.env");
    let example = home.path().join("data/termos/chief/config.example.env");
    assert_eq!(fs::read_to_string(&settings).unwrap(), fs::read_to_string(example).unwrap());
    assert!(text(&out).contains(&format!("Your settings are in {}", settings.display())), "{}", text(&out));
    assert!(text(&out).contains("then: tos chief check"), "{}", text(&out));
    // Its own help, not clap's.
    let help = text(&tos(home.path(), &sockets, &["chief", "--help"]));
    assert!(help.contains("usage: tos chief") && help.contains("new-job KIND"), "{help}");
}

#[test]
fn start_puts_the_poller_in_a_tab_that_runs_tos_chief_poll() {
    if !has_python() {
        eprintln!("skipped: no python3");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    // Socket paths must stay short, so not under the temporary folder.
    let sockets = std::env::temp_dir().join(format!("tchf-{}", std::process::id()));
    let session = format!("chief-{}", std::process::id());
    let bin = home.path().join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(bin.join("gh"), "#!/bin/sh\necho fake-token\n").unwrap();
    fs::set_permissions(bin.join("gh"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::create_dir_all(home.path().join("config/termos")).unwrap();
    fs::write(
        home.path().join("config/termos/chief.env"),
        format!("SESSION={session}\nGH_USER=tester\nPOLL_SECS=3600\n"),
    )
    .unwrap();
    let run = |args: &[&str]| tos(home.path(), &sockets, args);

    let out = run(&["chief", "start"]);
    let said = text(&out);
    let poller = || text(&run(&["-s", &session, "action", "list-panes", "-j", "-c", "-s", "-t"]));
    let deadline = Instant::now() + Duration::from_secs(10);
    while !poller().contains("chief poll") && Instant::now() < deadline {
        sleep(Duration::from_millis(100));
    }
    let panes = poller();
    let again = text(&run(&["chief", "start"]));
    let stopped = text(&run(&["chief", "stop"]));
    run(&["kill", &session]);
    run(&["delete-session", "-f", &session]);
    let _ = fs::remove_dir_all(&sockets);

    assert!(out.status.success(), "{said}");
    assert!(said.contains(&format!("poller started in tos session '{session}'")), "{said}");
    assert!(panes.contains(&format!("{TOS} chief poll")), "{panes}");
    assert!(again.contains("poller is already running"), "{again}");
    assert!(stopped.contains("poller stopped"), "{stopped}");
    // What it writes as it runs is in tos's state folder, not beside the script.
    assert!(home.path().join("state/termos/chief/chief.log").is_file());
    assert!(!home.path().join("data/termos/chief/chief.log").exists());
}

fn executable(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// Waits up to 15 seconds for `check` to give something.
fn wait_for<T>(mut check: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Some(found) = check() {
            return Some(found);
        }
        if Instant::now() > deadline {
            return None;
        }
        sleep(Duration::from_millis(100));
    }
}

/// The issue queue, start to finish: a file in todo/ gets a tab in the folder it names, where `tos claude` is
/// told which file to solve; closing the tab moves the file to done/.
#[test]
fn the_poller_works_through_the_issue_queue() {
    if !has_python() {
        eprintln!("skipped: no python3");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let sockets = std::env::temp_dir().join(format!("tchq-{}", std::process::id()));
    let session = format!("chiefq-{}", std::process::id());
    let (bin, queue, work) = (home.path().join("bin"), home.path().join("queue"), home.path().join("widgets"));
    for dir in [&bin, &queue.join("todo"), &work, &home.path().join("config/termos")] {
        fs::create_dir_all(dir).unwrap();
    }
    executable(&bin.join("gh"), "#!/bin/sh\necho fake-token\n");
    // Claude's stand-in writes down where it started and what it was given, then waits to be closed.
    executable(
        &bin.join("claude"),
        "#!/bin/sh\npwd > \"$HOME/claude-cwd\"\nprintf '%s\\n' \"$@\" > \"$HOME/claude-args\"\nexec sleep 300\n",
    );
    // The notification program's stand-in writes down what it was told, so nothing shows on the desktop.
    for notifier in ["notify-send", "osascript"] {
        executable(&bin.join(notifier), "#!/bin/sh\nprintf '%s\\n' \"$@\" >> \"$HOME/notified\"\n");
    }
    fs::write(
        home.path().join("config/termos/chief.env"),
        format!(
            "SESSION={session}\nGH_USER=tester\nPOLL_SECS=3600\nISSUES_DIR={}\nISSUE_POLL_SECS=1\n",
            queue.display()
        ),
    )
    .unwrap();
    let name = "2026-01-01-0900-widgets-export.md";
    let todo = queue.join("todo").join(name);
    fs::write(&todo, format!("---\nrepo: {}\n---\n# Export does nothing\n", work.display())).unwrap();
    // A file changed in the last few seconds is left alone, in case it's still being written.
    let earlier = std::time::SystemTime::now() - Duration::from_secs(60);
    fs::File::options().write(true).open(&todo).unwrap().set_modified(earlier).unwrap();
    let run = |args: &[&str]| tos(home.path(), &sockets, args);
    let tabs = || -> Vec<(String, u64)> {
        let out = run(&["-s", &session, "action", "list-tabs", "-j"]);
        let listed: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_default();
        let listed = listed.as_array().cloned().unwrap_or_default();
        listed
            .iter()
            .map(|t| (t["name"].as_str().unwrap_or_default().to_owned(), t["tab_id"].as_u64().unwrap_or_default()))
            .collect()
    };

    let started = text(&run(&["chief", "start"]));
    let args = wait_for(|| fs::read_to_string(home.path().join("claude-args")).ok().filter(|a| a.contains("Solve")));
    let cwd = fs::read_to_string(home.path().join("claude-cwd")).unwrap_or_default();
    let open = tabs();
    let guide = queue.join("CLAUDE.md").is_file();
    let doing = queue.join("doing").join(name);
    let was_doing = doing.is_file();
    if let Some((_, id)) = open.iter().find(|(tab, _)| tab == "iss-widgets-export") {
        run(&["-s", &session, "action", "close-tab-by-id", &id.to_string()]);
    }
    let done = wait_for(|| queue.join("done").join(name).is_file().then_some(()));
    let notified = fs::read_to_string(home.path().join("notified")).unwrap_or_default();
    let log = fs::read_to_string(home.path().join("state/termos/chief/chief.log")).unwrap_or_default();
    run(&["chief", "stop"]);
    run(&["kill", &session]);
    run(&["delete-session", "-f", &session]);
    let _ = fs::remove_dir_all(&sockets);

    assert!(started.contains("poller started"), "{started}");
    let args = args.unwrap_or_else(|| panic!("no tab started Claude. Tabs: {open:?}. Log:\n{log}"));
    assert!(open.iter().any(|(tab, _)| tab == "iss-widgets-export"), "{open:?}");
    assert!(was_doing && guide, "in doing: {was_doing}; the queue's CLAUDE.md: {guide}");
    assert_eq!(Path::new(cwd.trim()).canonicalize().unwrap(), work.canonicalize().unwrap());
    // `tos claude` started it: the launcher's instructions come first, then what chief adds.
    assert!(args.contains("--append-system-prompt\n"), "{args}");
    assert!(args.contains(&format!("--add-dir\n{}\n", queue.display())), "{args}");
    assert!(args.contains(&format!("Solve the issue in {}.", doing.display())), "{args}");
    assert!(args.contains("run tos chief done after"), "{args}");
    // The notification went to the stand-in, not to the desktop.
    assert!(notified.contains("tos chief: started issue - Export does nothing"), "{notified}");
    assert!(done.is_some(), "the issue didn't reach done/ after its tab closed. Log:\n{log}");
    assert!(!doing.exists());
}

/// A session restarted with the poller in it, twice. The first restart types what the poller's tab was started
/// with, `tos chief poll`. The second finds the poller as a command a shell started, saved as Python's command
/// line (`python3 …/chief.py poll`), which carries none of what `tos chief` tells the script: typed back as it
/// stands, the poller read no settings and polled with nothing to do. Both times it must come back as a poller
/// that `tos chief start` could have started.
#[test]
fn a_restarted_session_brings_the_poller_back_with_its_settings() {
    if !has_python() {
        eprintln!("skipped: no python3");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let sockets = std::env::temp_dir().join(format!("tchr-{}", std::process::id()));
    let session = format!("chiefr-{}", std::process::id());
    let (bin, queue, config) =
        (home.path().join("bin"), home.path().join("queue"), home.path().join("config/termos/chief.env"));
    for dir in [&bin, &queue, config.parent().unwrap()] {
        fs::create_dir_all(dir).unwrap();
    }
    executable(&bin.join("gh"), "#!/bin/sh\necho fake-token\n");
    fs::write(
        &config,
        format!(
            "SESSION={session}\nGH_USER=tester\nPOLL_SECS=3600\nISSUES_DIR={}\nISSUE_POLL_SECS=1\n",
            queue.display()
        ),
    )
    .unwrap();
    let run = |args: &[&str]| tos(home.path(), &sockets, args);
    let data = home.path().join("data/termos/chief");
    let log = || fs::read_to_string(home.path().join("state/termos/chief/chief.log")).unwrap_or_default();
    // A poller that has read the settings says so as it starts: who it polls as, and where the issue queue is.
    let pollers = || {
        let log = log();
        log.matches("poller started as @tester").count().min(log.matches("issue queue: ").count())
    };
    let wait_for_poller = |n: usize| wait_for(|| (pollers() == n).then_some(())).is_some();
    // The pane of the tab tos-chief: its id, and the command running in it.
    let poller_pane = || -> Option<(String, String)> {
        let out = run(&["-s", &session, "action", "list-panes", "-j", "-c", "-s", "-t"]);
        let panes: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
        let pane = panes.as_array()?.iter().find(|p| p["tab_name"] == "tos-chief")?;
        Some((pane["id"].to_string(), pane["pane_command"].as_str().unwrap_or_default().to_owned()))
    };

    let started = text(&run(&["chief", "start"]));
    let first = wait_for_poller(1);

    // The first restart, with `-f`, which runs every command that was running. The poller must start only once.
    run(&["kill", &session]);
    run(&["attach", "-b", "-f", &session]);
    let second = wait_for_poller(2);
    let shell_started = wait_for(|| poller_pane().filter(|(_, command)| command.contains("chief.py poll")));
    let again = text(&run(&["chief", "start"]));

    // The second restart, without `-f`: the poller's command runs by itself all the same.
    run(&["kill", &session]);
    run(&["attach", "-b", &session]);
    let typed = wait_for(|| {
        let (pane, _) = poller_pane()?;
        let screen = text(&run(&["-s", &session, "action", "dump-screen", "-p", &pane])).replace('\n', "");
        screen.contains("chief poll").then_some(screen) // the command's last words: all of it is typed
    });
    let third = wait_for_poller(3);
    let stopped = text(&run(&["chief", "stop"]));

    // The script by its own file name, as an older tos typed it back: it goes through `tos chief` by itself.
    let by_name =
        isolate(&mut Command::new("python3"), home.path(), &sockets).arg(data.join("chief.py")).arg("init").output();
    let by_name = by_name.map(|out| text(&out)).unwrap_or_default();

    run(&["kill", &session]);
    run(&["delete-session", "-f", &session]);
    let _ = fs::remove_dir_all(&sockets);

    assert!(started.contains("poller started"), "{started}");
    assert!(first, "the poller didn't start. Log:\n{}", log());
    assert!(second, "no poller with its settings after the first restart. Log:\n{}", log());
    // What this test is about: from here on the poller is a command a shell started, not the pane's own program.
    assert!(shell_started.is_some(), "the restored poller's pane doesn't run Python's command line");
    // Not "a poller is already running, but not in a tab": `start` found the one a shell started.
    assert!(again.contains(&format!("poller is already running in tos session '{session}'")), "{again}");
    let screen = typed.expect("the poller's tab didn't come back with its command typed");
    // Without spaces and quotes: a long line wraps on the screen, and a path with a space in it is typed quoted.
    let squeeze = |text: &str| text.chars().filter(|c| !c.is_whitespace() && *c != '\'').collect::<String>();
    assert!(squeeze(&screen).contains(&squeeze(&format!("{TOS} chief poll"))), "{screen}");
    assert!(!screen.contains("chief.py"), "{screen}");
    assert!(third, "no poller with its settings after the second restart. Log:\n{}", log());
    assert!(stopped.contains("poller stopped"), "{stopped}");
    // Nothing was read or written beside the script.
    for name in ["chief.log", "poller.lock", "state.json", "chief.env"] {
        assert!(!data.join(name).exists(), "{name} is beside the script");
    }
    assert!(by_name.contains(&format!("Your settings are in {}", config.display())), "{by_name}");
}

/// A session with a running poller, ended by `tos kill` (Ctrl+q ends it by the same code), `tos restart` and a
/// server killed without warning, as a reboot leaves it, and attached to again without `-f`: the
/// poller runs, without a key pressed, and is found. An ordinary command still waits, an issue being solved stays in
/// doing/, and a poller that was stopped stays stopped. Plan: docs/plans/2026-12-30-restored-poller-starts.md.
#[test]
fn the_poller_starts_by_itself_when_its_session_comes_back() {
    if !has_python() {
        eprintln!("skipped: no python3");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let sockets = std::env::temp_dir().join(format!("tchb-{}", std::process::id()));
    let session = format!("chiefb-{}", std::process::id());
    let (bin, queue, work) = (home.path().join("bin"), home.path().join("queue"), home.path().join("widgets"));
    for dir in [&bin, &queue.join("doing"), &work, &home.path().join("config/termos")] {
        fs::create_dir_all(dir).unwrap();
    }
    executable(&bin.join("gh"), "#!/bin/sh\necho fake-token\n");
    // Says nothing about its conversation, so the issue's tab comes back with its command waiting for Enter.
    executable(&bin.join("claude"), "#!/bin/sh\nexec sleep 300\n");
    executable(&bin.join("build"), "#!/bin/sh\necho built >> \"$HOME/built\"\nexec sleep 300\n");
    fs::write(
        home.path().join("config/termos/chief.env"),
        format!(
            "SESSION={session}\nGH_USER=tester\nPOLL_SECS=3600\nISSUES_DIR={}\nISSUE_POLL_SECS=1\n",
            queue.display()
        ),
    )
    .unwrap();
    let issue = queue.join("doing/2026-01-01-0900-widgets-export.md");
    fs::write(&issue, format!("---\nrepo: {}\n---\n# Export does nothing\n", work.display())).unwrap();
    let run = |args: &[&str]| tos(home.path(), &sockets, args);
    let log = || fs::read_to_string(home.path().join("state/termos/chief/chief.log")).unwrap_or_default();
    let wait_for_poller = |n: usize| wait_for(|| (log().matches("issue queue: ").count() == n).then_some(())).is_some();
    let built = || fs::read_to_string(home.path().join("built")).unwrap_or_default().lines().count();
    let panes = || text(&run(&["-s", &session, "action", "list-panes", "-j", "-c", "-s", "-t"]));
    // The session's server, by the last line about it in the session's log.
    let server = || {
        let log = fs::read_to_string(home.path().join(format!("state/termos/{session}.log"))).unwrap_or_default();
        let pid = log.rsplit_once("started (pid ").and_then(|(_, rest)| rest.split_once(')')).map(|(pid, _)| pid);
        pid.expect("the server's pid in its log").to_owned()
    };

    run(&["attach", "-b", &session]);
    let file = issue.to_str().unwrap();
    run(&["-s", &session, "action", "new-tab", "-n", "iss-widgets-export", "--", TOS, "chief", "run-issue", file]);
    run(&["-s", &session, "action", "new-tab", "-n", "build", "--", bin.join("build").to_str().unwrap()]);
    run(&["chief", "start"]);
    let mut started = vec![wait_for_poller(1)];
    let mut found = Vec::new();
    for (n, how) in [(2, "kill"), (3, "restart"), (4, "reboot")] {
        // The session is saved every 2 seconds, which is all a reboot leaves.
        run(&["-s", &session, "action", "save-session"]);
        match how {
            "kill" => drop(run(&["kill", &session])),
            "restart" => drop(run(&["restart", "-y", &session])),
            _ => {
                Command::new("kill").args(["-9", &server()]).status().unwrap();
                sleep(Duration::from_millis(500)); // its programs end as their terminals go
            }
        }
        if how != "restart" {
            run(&["attach", "-b", &session]);
        }
        // Typed at once, before the shell in the poller's tab is ready: it finds the poller that is about to start.
        found.push((how, text(&run(&["chief", "start"]))));
        started.push(wait_for_poller(n));
        sleep(Duration::from_millis(2500)); // two looks at the issue queue
    }
    let (listed, log_then, builds, in_doing) = (text(&run(&["chief", "ls"])), log(), built(), issue.is_file());

    let stopped = text(&run(&["chief", "stop"]));
    run(&["kill", &session]);
    run(&["attach", "-b", &session]);
    sleep(Duration::from_secs(3));
    let after_stop = panes();
    let pollers_after_stop = log().matches("issue queue: ").count();
    run(&["kill", &session]);
    run(&["delete-session", "-f", &session]);
    let _ = fs::remove_dir_all(&sockets);

    assert_eq!(started, [true; 4], "found: {found:?}. Log:\n{log_then}");
    for (how, said) in &found {
        assert!(said.contains(&format!("poller is already running in tos session '{session}'")), "{how}: {said}");
    }
    assert_eq!(log_then.matches("issue queue: ").count(), 4, "{log_then}");
    // In the list of open tabs once, and in the queue's once, as being solved.
    assert_eq!(listed.matches("iss-widgets-export").count(), 2, "{listed}");
    assert!(listed.contains("  doing  iss-widgets-export"), "{listed}");
    assert!(in_doing, "the issue left doing/. Log:\n{log_then}");
    assert!(!log_then.contains("back in todo") && !log_then.contains("issue done"), "{log_then}");
    assert_eq!(builds, 1, "an ordinary command ran again without Enter");
    assert!(stopped.contains("poller stopped"), "{stopped}");
    assert!(after_stop.contains("iss-widgets-export") && !after_stop.contains("tos-chief"), "{after_stop}");
    assert_eq!(pollers_after_stop, 4, "a stopped poller started again");
}

/// A session restarted with an issue's tab in it, twice: the tab goes back to the conversation it had, without the
/// first message, and still closes when Claude exits. Plan: docs/plans/2026-12-29-restart-resumes-claude.md.
#[test]
fn a_restarted_session_brings_an_issues_conversation_back() {
    if !has_python() {
        eprintln!("skipped: no python3");
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let sockets = std::env::temp_dir().join(format!("tchi-{}", std::process::id()));
    let session = format!("chiefi-{}", std::process::id());
    let (bin, queue, work) = (home.path().join("bin"), home.path().join("queue"), home.path().join("widgets"));
    for dir in [&bin, &queue.join("doing"), &work, &home.path().join("config/termos"), &home.path().join("talks/p")] {
        fs::create_dir_all(dir).unwrap();
    }
    executable(&bin.join("gh"), "#!/bin/sh\necho fake-token\n");
    // Claude's stand-in tells the hook its conversation, as Claude Code does, adds its arguments to a file, and
    // exits at the first line typed to it.
    executable(
        &bin.join("claude"),
        &format!(
            "#!/bin/sh\nprintf '{{\"hook_event_name\":\"SessionStart\",\"session_id\":\"7c1e\",\
             \"transcript_path\":\"%s/talks/p/7c1e.jsonl\"}}' \"$HOME\" | CLAUDE_PID=$$ '{TOS}' hook --agent claude\n\
             echo talk > \"$HOME/talks/p/7c1e.jsonl\"\necho \"$*\" | tr '\\n' ' ' >> \"$HOME/claude-args\"\n\
             echo >> \"$HOME/claude-args\"\nread -r line\n"
        ),
    );
    fs::write(
        home.path().join("config/termos/chief.env"),
        format!("SESSION={session}\nGH_USER=tester\nISSUES_DIR={}\n", queue.display()),
    )
    .unwrap();
    let issue = queue.join("doing/2026-01-01-0900-widgets-export.md");
    fs::write(&issue, format!("---\nrepo: {}\n---\n# Export does nothing\n", work.display())).unwrap();
    let run = |args: &[&str]| tos(home.path(), &sockets, args);
    let started = |n: usize| {
        wait_for(|| {
            let args = fs::read_to_string(home.path().join("claude-args")).unwrap_or_default();
            (args.matches('\n').count() == n).then(|| args.lines().last().unwrap_or_default().to_owned())
        })
    };
    // The issue's tab, as the poller opens it.
    let tab = || {
        let out = run(&["-s", &session, "action", "list-panes", "-j", "-c", "-s", "-t"]);
        let panes: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
        Some(panes.as_array()?.iter().find(|p| p["tab_name"] == "iss-widgets-export")?["id"].to_string())
    };

    run(&["attach", "-b", &session]);
    let file = issue.to_str().unwrap();
    run(&["-s", &session, "action", "new-tab", "-n", "iss-widgets-export", "--", TOS, "chief", "run-issue", file]);
    let first = started(1);
    let mut again = Vec::new();
    // It resumes with or without `-f`.
    for (n, args) in [(2, &["attach", "-b", &session][..]), (3, &["attach", "-b", "-f", &session][..])] {
        run(&["kill", &session]);
        run(args);
        again.push(started(n));
    }
    let open = tab();
    if let Some(pane) = &open {
        run(&["-s", &session, "action", "write-chars", "-p", pane, "bye\r"]);
    }
    let closed = wait_for(|| tab().is_none().then_some(()));
    run(&["kill", &session]);
    run(&["delete-session", "-f", &session]);
    let _ = fs::remove_dir_all(&sockets);

    let first = first.expect("the issue's tab didn't start Claude");
    assert!(first.contains("Solve the issue in ") && !first.contains("--resume"), "{first}");
    for args in again {
        let args = args.expect("the issue's tab didn't start Claude again");
        assert!(args.trim_end().ends_with("-n iss-widgets-export --resume 7c1e"), "{args}");
        assert!(!args.contains("Solve the issue in "), "{args}");
        assert!(args.contains("--append-system-prompt") && args.contains("claude-settings-issue.json"), "{args}");
    }
    assert!(open.is_some(), "the tab lost its name");
    assert!(closed.is_some(), "the tab stayed open after Claude exited");
}
