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

/// `tos ARGS` with every folder it uses inside `home`, and nothing of the pane these tests may run in: not
/// `tos`'s variables, and not the ones a tab that `tos chief` opened has.
fn tos(home: &Path, sockets: &Path, args: &[&str]) -> Output {
    let path = std::env::var("PATH").unwrap_or_default();
    Command::new(TOS)
        .args(args)
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("TOS_STATE_DIR", home.join("state/termos"))
        .env("TOS_SOCKET_DIR", sockets)
        .env("TOS_CHIEF_GITHUB_API", "http://127.0.0.1:9")
        .env("PATH", format!("{}:{path}", home.join("bin").display()))
        .env_remove("TOS_SESSION")
        .env_remove("TOS_PANE_ID")
        .env_remove("TOS_CHIEF_TAB")
        .output()
        .expect("running tos")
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
