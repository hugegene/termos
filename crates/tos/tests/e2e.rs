//! End-to-end tests: run `tos attach` in a pseudo-terminal, with `alacritty_terminal` playing the user's
//! terminal, type keys and clicks into it, and read back what the screen shows.
//!
//! Every test uses its own socket folder, state folder and session name, so it never touches real sessions.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, EventLoopSender, Msg};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::tty;

const TOS: &str = env!("CARGO_BIN_EXE_tos");
const TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Default)]
struct Proxy {
    sender: Arc<Mutex<Option<EventLoopSender>>>,
    clipboard: Arc<Mutex<Vec<String>>>,
    exited: Arc<AtomicBool>,
}

impl EventListener for Proxy {
    fn send_event(&self, event: Event) {
        match event {
            // Answers to the client's terminal queries go back to it.
            Event::PtyWrite(text) => {
                if let Some(tx) = self.sender.lock().unwrap().as_ref() {
                    let _ = tx.send(Msg::Input(text.into_bytes().into()));
                }
            }
            Event::ClipboardStore(_, text) => self.clipboard.lock().unwrap().push(text),
            Event::ChildExit(_) | Event::Exit => self.exited.store(true, Ordering::SeqCst),
            _ => {}
        }
    }
}

struct Size(usize, usize);

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.1
    }
    fn screen_lines(&self) -> usize {
        self.1
    }
    fn columns(&self) -> usize {
        self.0
    }
}

/// An isolated tos setup: its own folders, environment and session name.
struct Env {
    _dir: tempfile::TempDir,
    root: PathBuf,
    sock: PathBuf,
    session: String,
    vars: Vec<(String, String)>,
    /// The cell size in pixels that the test terminal reports.
    cell: (u16, u16),
    /// Whether the test terminal speaks the kitty keyboard protocol, as Ghostty does.
    kitty_keys: bool,
}

impl Env {
    fn new(session: &str) -> Env {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        // Unix socket paths must be short, so sockets live directly under /tmp.
        let sock = PathBuf::from(format!("/tmp/tost-{}-{session}", std::process::id()));
        let vars = vec![
            ("TOS_SOCKET_DIR".to_owned(), sock.display().to_string()),
            ("TOS_STATE_DIR".to_owned(), root.join("state").display().to_string()),
            ("XDG_DATA_HOME".to_owned(), root.join("data").display().to_string()),
            // dash, because on macOS /bin/sh is bash, and bash's startup files there can replace PS1. An
            // interactive dash reads none unless $ENV is set. Ubuntu and macOS both have /bin/dash.
            ("SHELL".to_owned(), "/bin/dash".to_owned()),
            ("PS1".to_owned(), "$ ".to_owned()),
            ("TOS_EDITOR".to_owned(), String::new()),
            // No requests to GitHub from tests; `update_notice_shows_a_newer_release` turns it back on.
            ("TOS_NO_UPDATE_CHECK".to_owned(), "1".to_owned()),
        ];
        Env { _dir: dir, root, sock, session: session.to_owned(), vars, cell: (8, 16), kitty_keys: false }
    }

    fn set(&mut self, key: &str, value: &str) {
        self.vars.retain(|(k, _)| k != key);
        self.vars.push((key.to_owned(), value.to_owned()));
    }

    /// Runs `tos -s <session> <args>` and returns its output; panics if it fails.
    fn tos(&self, args: &[&str]) -> String {
        let out = Command::new(TOS)
            .arg("-s")
            .arg(&self.session)
            .args(args)
            .envs(self.vars.iter().map(|(k, v)| (k, v)))
            .env_remove("TOS_SESSION")
            .output()
            .unwrap();
        assert!(out.status.success(), "tos {args:?} failed: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// Runs `tos <args>` (no `-s`) outside any session and returns its output, failed or not.
    fn run(&self, args: &[&str]) -> std::process::Output {
        Command::new(TOS)
            .args(args)
            .envs(self.vars.iter().map(|(k, v)| (k, v)))
            .env_remove("TOS_SESSION")
            .output()
            .unwrap()
    }

    /// Like `run`, but panics if it fails, and returns stdout.
    fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert!(out.status.success(), "tos {args:?} failed: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn panes(&self) -> Vec<serde_json::Value> {
        serde_json::from_str(&self.tos(&["list-panes", "-j"])).unwrap()
    }

    fn focused(&self) -> u64 {
        self.panes().iter().find(|p| p["focused"] == true).map(|p| p["id"].as_u64().unwrap()).unwrap()
    }

    fn attach(&self, cols: u16, rows: u16) -> Screen {
        Screen::spawn(self, &["-s", &self.session, "attach"], cols, rows)
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ =
            Command::new(TOS).args(["-s", &self.session, "kill"]).envs(self.vars.iter().map(|(k, v)| (k, v))).output();
        // Any other session a test started in this socket folder.
        let _ = self.run(&["kill-all-sessions", "-y"]);
        let _ = fs::remove_dir_all(&self.sock);
    }
}

/// A terminal window running a command.
struct Screen {
    term: Arc<FairMutex<Term<Proxy>>>,
    tx: EventLoopSender,
    proxy: Proxy,
}

impl Screen {
    fn spawn(env: &Env, args: &[&str], cols: u16, rows: u16) -> Screen {
        Screen::spawn_program(env, Path::new(TOS), args, cols, rows)
    }

    /// Like `spawn`, with `program` in place of this build's `tos`: a copy of it that a test goes on to replace.
    fn spawn_program(env: &Env, program: &Path, args: &[&str], cols: u16, rows: u16) -> Screen {
        let proxy = Proxy::default();
        let size = Size(usize::from(cols), usize::from(rows));
        let config = Config { kitty_keyboard: env.kitty_keys, ..Config::default() };
        let term = Arc::new(FairMutex::new(Term::new(config, &size, proxy.clone())));
        let mut vars: HashMap<String, String> = env.vars.iter().cloned().collect();
        vars.insert("TERM".into(), "xterm-256color".into());
        let options = tty::Options {
            shell: Some(tty::Shell::new(
                program.to_string_lossy().into_owned(),
                args.iter().map(|s| s.to_string()).collect(),
            )),
            working_directory: Some(env.root.clone()),
            drain_on_exit: true,
            env: vars,
        };
        let ws = WindowSize { num_lines: rows, num_cols: cols, cell_width: env.cell.0, cell_height: env.cell.1 };
        let pty = tty::new(&options, ws, 0).unwrap();
        let event_loop = EventLoop::new(term.clone(), proxy.clone(), pty, true, false).unwrap();
        let tx = event_loop.channel();
        *proxy.sender.lock().unwrap() = Some(tx.clone());
        drop(event_loop.spawn());
        Screen { term, tx, proxy }
    }

    fn send(&self, bytes: &[u8]) {
        self.tx.send(Msg::Input(bytes.to_vec().into())).unwrap();
        sleep(Duration::from_millis(80));
    }

    fn text(&self) -> String {
        let term = self.term.lock();
        let grid = term.grid();
        let mut out = Vec::new();
        for line in 0..grid.screen_lines() as i32 {
            let row = &grid[Line(line)];
            let mut s = String::new();
            for col in 0..grid.columns() {
                let cell = &row[Column(col)];
                if !cell.flags.contains(Flags::WIDE_CHAR_SPACER) {
                    s.push(cell.c);
                }
            }
            out.push(s.trim_end().to_owned());
        }
        out.join("\n")
    }

    fn wait_until(&self, what: &str, check: impl Fn(&str) -> bool) -> String {
        self.wait_within(TIMEOUT, what, check)
    }

    fn wait_within(&self, timeout: Duration, what: &str, check: impl Fn(&str) -> bool) -> String {
        let start = Instant::now();
        loop {
            let text = self.text();
            if check(&text) {
                return text;
            }
            if start.elapsed() > timeout {
                panic!("timed out waiting for {what}; the screen shows:\n{text}");
            }
            sleep(Duration::from_millis(50));
        }
    }

    fn wait_for(&self, needle: &str) -> String {
        self.wait_until(needle, |t| t.contains(needle))
    }

    fn wait_exit(&self) {
        let start = Instant::now();
        while !self.proxy.exited.load(Ordering::SeqCst) {
            assert!(start.elapsed() < TIMEOUT, "the client didn't exit; the screen shows:\n{}", self.text());
            sleep(Duration::from_millis(50));
        }
    }
}

fn wait<T>(what: &str, f: impl Fn() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(start.elapsed() < TIMEOUT, "timed out waiting for {what}");
        sleep(Duration::from_millis(50));
    }
}

/// A screen line without the pane frame's side lines.
fn unframe(line: &str) -> &str {
    line.trim().trim_matches('│').trim()
}

/// An SGR mouse report as a terminal sends it (1-based coordinates).
fn click(x: u16, y: u16) -> Vec<u8> {
    format!("\x1b[<0;{};{}M\x1b[<0;{};{}m", x + 1, y + 1, x + 1, y + 1).into_bytes()
}

#[test]
fn attach_type_split_detach_reattach() {
    let env = Env::new("e2e-attach");
    let s = env.attach(100, 30);
    s.wait_for("<g> LOCK");
    s.wait_for("$");
    // Every pane has a frame.
    let text = s.wait_for("┌");
    assert!(text.lines().nth(1).unwrap().starts_with('┌'), "a frame at the top left:\n{text}");
    s.send(b"echo hi-there\r");
    s.wait_until("command output", |t| t.lines().any(|l| unframe(l) == "hi-there"));

    // Ctrl+P r opens a pane on the right; the new pane gets focus.
    s.send(b"\x10r");
    wait("two panes", || (env.panes().len() == 2).then_some(()));
    let text = s.wait_for("┐┌");
    assert!(text.lines().nth(5).unwrap().contains("││"), "two frames side by side:\n{text}");
    assert_eq!(env.focused(), 2);

    // Clicking the left pane focuses it.
    s.send(&click(5, 5));
    wait("pane 1 focused", || (env.focused() == 1).then_some(()));

    // Ctrl+O d detaches; the session keeps running.
    s.send(b"\x0fd");
    s.wait_exit();
    s.wait_for("[detached from session e2e-attach]");
    assert!(env.tos(&["ls"]).contains("e2e-attach [1 tabs, 0 attached]"));

    // Reattaching shows the same panes and their content.
    let s2 = env.attach(100, 30);
    s2.wait_until("old output", |t| t.lines().any(|l| l.contains("hi-there")));
    assert_eq!(env.panes().len(), 2);
}

/// A pane's shell keeps the `PATH` order it inherits, as a Python environment activated in the first terminal
/// left it. As a login shell, zsh on macOS runs `/etc/zprofile`, whose `path_helper` moves the system folders
/// to the front. Plan: docs/plans/2026-12-19-macos-pane-shell.md.
#[cfg(target_os = "macos")]
#[test]
fn pane_shell_keeps_the_inherited_path_order() {
    let mut env = Env::new("e2e-path");
    let first = env.root.join("tos-test-env");
    fs::create_dir_all(&first).unwrap();
    env.set("PATH", &format!("{}:{}", first.display(), std::env::var("PATH").unwrap()));
    env.set("SHELL", "/bin/zsh");
    // The test's own zsh files instead of the runner's. A .zshrc also keeps zsh's new-user menu away.
    let zdotdir = env.root.join("zdotdir");
    fs::create_dir_all(&zdotdir).unwrap();
    fs::write(zdotdir.join(".zshrc"), "PS1='$ '\n").unwrap();
    env.set("ZDOTDIR", &zdotdir.display().to_string());
    let s = env.attach(100, 30);
    s.wait_for("$");
    // The last part of PATH's first folder, short so the line can't wrap.
    s.send(b"echo first-${${PATH%%:*}:t}\r");
    s.wait_until("PATH's first folder", |t| t.lines().any(|l| unframe(l) == "first-tos-test-env"));
}

#[test]
fn tabs_by_key_and_click() {
    let env = Env::new("e2e-tabs");
    let s = env.attach(100, 30);
    s.wait_for(" 1 ");
    // Ctrl+T n opens a tab.
    s.send(b"\x14n");
    s.wait_for(" 2 ");
    let tab_of = |id: u64| env.panes().iter().find(|p| p["id"] == id).map(|p| p["tab"].as_u64().unwrap());
    assert_eq!(tab_of(env.focused()), Some(2));
    // Click the first tab in the tab bar.
    s.send(&click(1, 0));
    wait("tab 1 active", || (tab_of(env.focused()) == Some(1)).then_some(()));
    // Ctrl+T r renames it; the old name is cleared first, as in zellij.
    s.send(b"\x14r");
    s.send(b"work\r");
    let text = s.wait_for(" 1 work ");
    // A click on tab 2's × closes it, though tab 1 is active.
    let bar = text.lines().next().unwrap();
    let two = bar.find(" 2 ").unwrap();
    let x = bar[..two].chars().count() + bar[two..].chars().position(|c| c == '×').unwrap();
    s.send(&click(x as u16, 0));
    wait("tab 2 closed", || {
        let tabs = json(&env.tos(&["action", "list-tabs", "-j"]));
        (tabs.as_array().unwrap().len() == 1).then_some(())
    });
    s.wait_until("the bar without tab 2", |t| t.lines().next().is_some_and(|l| l.starts_with(" 1 work ×   + ")));
}

/// The finder shows files and edits none (docs/plans/2026-12-27-finder-view-only.md).
#[test]
fn finder_previews_and_never_edits() {
    let mut env = Env::new("e2e-finder");
    let files = env.root.join("files");
    fs::create_dir_all(files.join("sub")).unwrap();
    fs::write(files.join("notes.md"), "# Notes Title\n\nSome *body* text.\n\n- one\n- two\n").unwrap();
    fs::write(files.join("data.csv"), "name,qty\napple,3\npear,10\n").unwrap();
    fs::write(files.join("code.rs"), "fn main() {\n    println!(\"hi\");\n}\n").unwrap();
    // A fake editor, which the finder must never start: it shows which file it got, waits for a line, then
    // appends to the file.
    let editor = env.root.join("fake-editor");
    fs::write(&editor, "#!/bin/sh\necho \"EDITING $1\"\nread line\necho \"$line\" >> \"$1\"\n").unwrap();
    std::os::unix::fs::PermissionsExt::set_mode(&mut fs::metadata(&editor).unwrap().permissions(), 0o755);
    Command::new("chmod").arg("755").arg(&editor).status().unwrap();
    env.set("TOS_EDITOR", &editor.display().to_string());

    env.tos(&["start"]);
    // `tos finder` from inside the session opens a tab without attaching.
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    let s = env.attach(120, 30);
    // Folders first, then files by name; the first entry (an empty folder) is previewed.
    let text = s.wait_for("(empty folder)");
    let order: Vec<usize> = ["sub/", "code.rs", "data.csv", "notes.md"].iter().map(|n| text.find(n).unwrap()).collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "listing order:\n{text}");

    s.send(b"j");
    s.wait_for("1 │ fn main() {");
    s.send(b"j");
    let text = s.wait_for("apple");
    assert!(text.contains("─┼─") && text.contains("pear"), "csv table:\n{text}");
    s.send(b"j");
    let text = s.wait_for("Notes Title");
    assert!(!text.contains("# Notes"), "headings are rendered, not raw:\n{text}");
    assert!(text.contains("• one"), "list bullets:\n{text}");

    // Enter in the list focuses the preview, whose caption offers no editing (the rest of it doesn't fit beside
    // the key list at 120 columns).
    s.send(b"\r");
    s.wait_until("the preview's caption", |t| t.lines().last().is_some_and(|l| l.contains("o app · [ ] page")));
    assert!(!s.text().contains("Enter edit"), "{}", s.text());
    // Enter in the preview, which opened the editor until 2026-12-27, says the finder doesn't edit. `e` and `E`,
    // which opened it too, do nothing.
    s.send(b"\r");
    s.wait_for("the finder doesn't edit files: o opens it in its default app");
    s.send(b"eE");
    sleep(Duration::from_millis(400));
    assert!(!s.text().contains("EDITING"), "the finder started the editor:\n{}", s.text());
    assert!(env.panes().iter().all(|p| p.get("editor_pane").is_none()), "list-panes still has editor_pane");
    assert_eq!(
        fs::read_to_string(files.join("notes.md")).unwrap(),
        "# Notes Title\n\nSome *body* text.\n\n- one\n- two\n"
    );

    // ← back to the list. Filter: / then letters narrows the list.
    s.send(b"\x1b[D");
    s.wait_until("the list's caption", |t| t.lines().last().is_some_and(|l| l.ends_with("o app · ←→ focus")));
    s.send(b"/csv");
    let text = s.wait_for("/csv");
    assert!(text.contains("data.csv") && !text.contains("code.rs"), "filtered list:\n{text}");
    let dump = env.tos(&["dump-screen"]);
    assert!(dump.contains("data.csv"), "{dump}");
}

#[test]
fn select_mode_search_and_osc52() {
    let env = Env::new("e2e-copy");
    let s = env.attach(100, 30);
    s.wait_for("$");
    s.send(b"echo alpha-beta-gamma\r");
    s.wait_until("output", |t| t.lines().any(|l| unframe(l) == "alpha-beta-gamma"));
    // Ctrl+S is scroll mode; v selects with vi keys.
    s.send(b"\x13v");
    s.wait_for("SELECT");
    // Search backwards, select the word, copy it.
    s.send(b"?alpha\r");
    s.send(b"v");
    s.send(b"e");
    s.send(b"y");
    let clip = wait("clipboard", || s.proxy.clipboard.lock().unwrap().last().cloned());
    assert_eq!(clip, "alpha-beta-gamma");
    s.wait_for("copied 16 characters");
}

#[test]
fn scrollback_with_the_wheel() {
    let env = Env::new("e2e-scroll");
    let s = env.attach(80, 24);
    s.wait_for("$");
    s.send(b"seq 1 200\r");
    s.wait_for("200");
    // Three wheel-up reports scroll 9 lines back; the indicator shows the position.
    for _ in 0..3 {
        s.send(b"\x1b[<64;5;5M");
    }
    s.wait_for("SCROLL: 9/");
    // Typing jumps back to the bottom.
    s.send(b"x");
    s.wait_until("back at the bottom", |t| !t.contains("SCROLL:"));
}

#[test]
fn tabs_in_output_stay_in_place_when_scrolling() {
    let env = Env::new("e2e-tabs-scroll");
    let s = env.attach(80, 24);
    s.wait_for("$");
    // Lines like `git status` prints: every other one starts with a tab.
    s.send(b"printf 'plain %s xxxxxxxxxxxx\\n\\tmodified:   f%s.rs\\n' $(seq 1 80)\r");
    s.wait_for("f80.rs");
    // One wheel report scrolls 3 lines, so rows that held a plain line now hold a tabbed one, and back.
    for _ in 0..4 {
        s.send(b"\x1b[<64;5;5M");
        s.wait_for("SCROLL:");
        let text = s.text();
        for line in text.lines().filter(|l| l.contains("plain") || l.contains("modified")) {
            // A tab at the start moves to column 8.
            let ok = line.starts_with("│plain ") && unframe(line).ends_with("xxxxxxxxxxxx")
                || line.starts_with("│        modified:   f") && unframe(line).ends_with(".rs");
            assert!(ok, "a line out of place: {line:?}\nthe screen shows:\n{text}");
        }
    }
    // The pane's text has the tab as blanks too, as the screen shows it.
    let dump = env.tos(&["dump-screen"]);
    assert!(dump.contains("\n        modified:   f80.rs") && !dump.contains('\t'), "{dump:?}");
}

#[test]
fn programs_exiting_close_panes_and_the_session() {
    let env = Env::new("e2e-exit");
    env.tos(&["start"]);
    env.tos(&["action", "split", "down", "--", "/bin/sh", "-c", "sleep 0.3"]);
    assert_eq!(env.panes().len(), 2);
    wait("the split to close", || (env.panes().len() == 1).then_some(()));
    env.tos(&["action", "write-chars", "--enter", "exit"]);
    // zellij's name for `ls` works too.
    wait("the session to end", || (!env.tos(&["list-sessions"]).contains("e2e-exit")).then_some(()));
    assert!(!Path::new(&env.sock).join("e2e-exit.sock").exists());
}

#[test]
fn drag_to_select_copies() {
    let env = Env::new("e2e-drag");
    let s = env.attach(80, 24);
    s.wait_for("$");
    s.send(b"echo one two three\r");
    let text = s.wait_until("output", |t| t.lines().any(|l| unframe(l) == "one two three"));
    let y = text.lines().position(|l| unframe(l) == "one two three").unwrap() as u16;
    // The frame shifts the text one column right. Press on "two", drag to the end of "three", release.
    s.send(format!("\x1b[<0;6;{}M", y + 1).as_bytes());
    s.send(format!("\x1b[<32;10;{}M", y + 1).as_bytes());
    s.send(format!("\x1b[<32;14;{}M", y + 1).as_bytes());
    s.send(format!("\x1b[<0;14;{}m", y + 1).as_bytes());
    let clip = wait("clipboard", || s.proxy.clipboard.lock().unwrap().last().cloned());
    assert_eq!(clip, "two three");
    // Double-click selects a word.
    s.send(format!("\x1b[<0;3;{y1}M\x1b[<0;3;{y1}m\x1b[<0;3;{y1}M\x1b[<0;3;{y1}m", y1 = y + 1).as_bytes());
    wait("word copied", || (s.proxy.clipboard.lock().unwrap().last().map(String::as_str) == Some("one")).then_some(()));
}

#[test]
fn finder_refreshes_when_the_folder_changes() {
    let env = Env::new("e2e-watch");
    let files = env.root.join("w");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("first.txt"), "1").unwrap();
    env.tos(&["start"]);
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = env.attach(100, 24);
    s.wait_for("first.txt");
    fs::write(files.join("second.txt"), "2").unwrap();
    s.wait_for("second.txt");
}

#[test]
fn finder_shows_hidden_files_until_dot() {
    let env = Env::new("e2e-hidden");
    let files = env.root.join("h");
    fs::create_dir_all(files.join("sub")).unwrap();
    fs::write(files.join(".hidden"), "secret\n").unwrap();
    fs::write(files.join("seen"), "plain\n").unwrap();
    fs::write(files.join("sub/.inner"), "x\n").unwrap();
    env.tos(&["start"]);
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = env.attach(100, 24);
    // The folder comes first and is previewed, with its hidden file.
    let text = s.wait_for(".inner");
    assert!(text.contains(".hidden") && text.contains("seen") && !text.contains("1 hidden"), "{text}");
    s.send(b".");
    let text = s.wait_until("hidden files left out", |t| t.contains("1 hidden") && t.contains("(empty folder)"));
    assert!(!text.contains(".hidden") && !text.contains(".inner") && text.contains("seen"), "{text}");
    s.send(b".");
    s.wait_until("hidden files back", |t| t.contains(".hidden") && t.contains(".inner") && !t.contains("1 hidden"));
}

#[test]
fn finder_menu_renames_and_deletes() {
    let mut env = Env::new("e2e-menu");
    // A trash that always fails, so Delete asks before deleting for good and the user's trash is never used.
    env.set("TOS_TRASH", "false");
    let files = env.root.join("m");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("keep.txt"), "keep\n").unwrap();
    fs::write(files.join("old.txt"), "old\n").unwrap();
    env.tos(&["start"]);
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = env.attach(100, 24);
    let text = s.wait_for(" old.txt");
    let (y, line) = text.lines().enumerate().find(|(_, l)| l.contains(" old.txt")).unwrap();
    let x = line.chars().position(|c| c == 'o').unwrap() + 1;
    // A right-click on old.txt selects it and opens the menu.
    s.send(format!("\x1b[<2;{x};{y1}M\x1b[<2;{x};{y1}m", y1 = y + 1).as_bytes());
    s.wait_for("Copy path");
    // Rename it: clear the field, type the new name, Enter.
    s.send(b"r");
    s.send(b"\x15new.txt\r");
    s.wait_until("the renamed file", |t| t.contains(" new.txt") && t.contains("renamed 'old.txt' to 'new.txt'"));
    assert!(files.join("new.txt").exists() && !files.join("old.txt").exists());
    // Delete it: the trash fails, so it asks; y deletes it for good.
    s.send(b"md");
    s.wait_for("Delete it for good? y / n");
    s.send(b"y");
    s.wait_for("deleted 'new.txt'");
    assert!(!files.join("new.txt").exists() && files.join("keep.txt").exists());
    // A right-click on empty space below the files opens New file and New folder; N, a name and Enter make a
    // folder there.
    s.send(format!("\x1b[<2;{x};{y1}M\x1b[<2;{x};{y1}m", y1 = y + 4).as_bytes());
    s.wait_for("New folder");
    s.send(b"N");
    s.wait_for("new folder");
    s.send(b"drafts\r");
    s.wait_until("the new folder", |t| t.contains(" drafts/") && t.contains("created folder 'drafts'"));
    assert!(files.join("drafts").is_dir());
}

#[test]
fn finder_follows_markdown_links() {
    let env = Env::new("e2e-links");
    let files = env.root.join("l");
    fs::create_dir_all(files.join("sub")).unwrap();
    fs::write(files.join("a.md"), "# Page A\n\nSee [the bee](sub/b.md) here, or [gone](nope.md).\n").unwrap();
    fs::write(files.join("sub/b.md"), "# Bee Title\n\nBack to [a](../a.md).\n").unwrap();
    env.tos(&["start"]);
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success());
    // Wide enough for the preview's key hints after the mode list.
    let s = env.attach(160, 30);
    s.wait_for("sub/");
    s.send(b"j");
    let text = s.wait_for("See the bee here");
    // Where a word is on screen: (column, row).
    let at = |text: &str, word: &str| {
        let (row, line) = text.lines().enumerate().find(|(_, l)| l.contains(word)).unwrap();
        let col = line[..line.find(word).unwrap()].chars().count();
        (col as u16, row as u16)
    };

    // A click on the link previews sub/b.md, and the list moves to sub/ with it selected.
    let (x, y) = at(&text, "the bee");
    s.send(&click(x + 2, y));
    let text = s.wait_for("Bee Title");
    assert!(text.contains("l/sub"), "the list shows sub/:\n{text}");
    s.wait_for("Backspace back · ←→ focus");

    // Backspace (the click focused the preview) goes back to a.md.
    s.send(b"\x7f");
    let text = s.wait_for("See the bee here");
    assert!(!text.contains("Bee Title"), "back on a.md:\n{text}");

    // A link to a missing file says so.
    let (x, y) = at(&text, "gone");
    s.send(&click(x, y));
    s.wait_for("no such file: nope.md");
}

/// Plan: docs/plans/2026-11-21-preview-select-copy.md.
#[test]
fn drag_in_the_finder_preview_copies() {
    let env = Env::new("e2e-pcopy");
    let files = env.root.join("p");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("notes.txt"), "alpha beta\ngamma delta\n").unwrap();
    env.tos(&["start"]);
    open_finder(&env, &files);
    // Wide enough for the caption after the mode list.
    let s = env.attach(150, 24);
    let text = s.wait_for("gamma delta");
    let at = |word: &str| {
        let (row, line) = text.lines().enumerate().find(|(_, l)| l.contains(word)).unwrap();
        let col = line[..line.find(word).unwrap()].chars().count();
        (col as u16 + 1, row as u16 + 1)
    };
    // Press on "beta", drag to the end of "delta", and let go over the file list.
    let ((x0, y0), (x1, y1)) = (at("beta"), at("delta"));
    s.send(format!("\x1b[<0;{x0};{y0}M\x1b[<32;{};{y1}M\x1b[<0;3;{y1}m", x1 + 4).as_bytes());
    let clip = wait("clipboard", || s.proxy.clipboard.lock().unwrap().last().cloned());
    assert_eq!(clip, "beta\ngamma delta");
    s.wait_for("copied 2 lines");
    s.wait_for("Ctrl+c copy · Esc clear");

    // The press focused the preview, where Ctrl+c copies it again.
    s.send(b"\x03");
    wait("copied again", || (s.proxy.clipboard.lock().unwrap().len() == 2).then_some(()));

    // Esc clears it (sent alone: Esc and v together read as Alt+v).
    s.send(b"\x1b");
    s.wait_until("the selection cleared", |t| !t.contains("Esc clear"));
    // v selects lines from the top of the preview; j adds one and y copies them.
    s.send(b"v");
    s.wait_for("j/k extend");
    s.send(b"jy");
    wait("lines copied", || {
        (s.proxy.clipboard.lock().unwrap().last().map(String::as_str) == Some("alpha beta\ngamma delta")).then_some(())
    });
}

#[test]
fn slash_finds_in_the_finder_preview() {
    let env = Env::new("e2e-pfind");
    let files = env.root.join("p");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("notes.txt"), "alpha needle\ngamma\nNeedle delta\n").unwrap();
    env.tos(&["start"]);
    open_finder(&env, &files);
    // Wide enough for the caption after the mode list.
    let s = env.attach(150, 24);
    s.wait_for("Needle delta");
    // l focuses the preview; / and the word find in it as it's typed, in either case.
    s.send(b"l");
    s.wait_for("/ find");
    s.send(b"/needle");
    s.wait_for("/needle▏ · match 1 of 2");
    s.wait_for("type to find · Enter keep · Esc cancel");
    s.send(b"\r");
    s.wait_for("n next · N previous · v select · Esc clear");
    s.send(b"n");
    s.wait_for("/needle · match 2 of 2");
    // Esc clears the matches; the preview keeps focus.
    s.send(b"\x1b");
    s.wait_until("the matches cleared", |t| !t.contains("/needle") && t.contains("/ find"));
}

#[test]
fn zellij_modes() {
    let env = Env::new("e2e-modes");
    let s = env.attach(100, 30);
    s.wait_for("<g> LOCK");
    s.wait_for("$");
    let x_of = |id: u64| env.panes().iter().find(|p| p["id"] == id).map(|p| p["x"].as_u64().unwrap()).unwrap();
    let cols_of = |id: u64| env.panes().iter().find(|p| p["id"] == id).map(|p| p["cols"].as_u64().unwrap()).unwrap();

    // Pane mode shows its keys; Esc goes back.
    s.send(b"\x10");
    s.wait_for(" PANE ");
    s.send(b"\x1b");
    s.wait_for("<g> LOCK");

    // Ctrl+B isn't a mode: the shell gets it, so `echo a^Bb` prints "ab". If tos took Ctrl+B (tmux mode,
    // before 2026-11-17), it would take b too, and Enter would only leave the mode.
    s.send(b"echo a\x02b\r");
    s.wait_until("ab printed", |t| t.lines().any(|l| unframe(l).starts_with("ab")));
    assert!(s.text().contains("<g> LOCK"), "still normal mode:\n{}", s.text());

    // Locked mode passes Ctrl+P to the program instead of switching mode.
    s.send(b"\x07");
    s.wait_for(" LOCKED ");
    s.send(b"\x10");
    sleep(Duration::from_millis(200));
    assert!(s.text().contains(" LOCKED "), "still locked:\n{}", s.text());
    s.send(b"\x07");
    s.wait_for("<g> LOCK");

    // Alt+N opens a pane where there's room: to the right on a wide screen.
    s.send(b"\x1bn");
    wait("two panes", || (env.panes().len() == 2).then_some(()));
    assert_eq!(env.focused(), 2);
    assert!(x_of(2) > x_of(1));

    // Move mode: h swaps the focused pane with its left neighbour.
    s.send(b"\x08h");
    wait("panes swapped", || (x_of(2) < x_of(1)).then_some(()));
    s.send(b"\x1b");

    // Resize mode: l grows the focused (now left) pane's right side.
    let before = cols_of(2);
    s.send(b"\x0el\x1b");
    wait("pane grew", || (cols_of(2) > before).then_some(()));

    // Ctrl+P z turns frames off and on.
    s.send(b"\x10z");
    s.wait_until("frames off", |t| !t.contains('┌'));
    s.send(b"\x10z");
    s.wait_for("┌");

    // Ctrl+T b breaks the focused pane out into its own tab.
    s.send(b"\x14b");
    s.wait_for(" 2 ");
    let tabs: Vec<u64> = env.panes().iter().map(|p| p["tab"].as_u64().unwrap()).collect();
    assert_eq!(tabs, vec![1, 2]);

    // Ctrl+P c renames the pane; the frame shows the name.
    s.send(b"\x10cbuild\r");
    s.wait_for("┌ build ");

    // Ctrl+P x closes the pane (and its tab) without asking, as in zellij.
    s.send(b"\x10x");
    wait("one pane", || (env.panes().len() == 1).then_some(()));

    // Ctrl+Q asks before ending the session.
    s.send(b"\x11");
    s.wait_for("QUIT?");
    s.send(b"n");
    s.wait_for("<g> LOCK");
    assert_eq!(env.panes().len(), 1);
}

#[test]
fn scroll_mode_search() {
    let env = Env::new("e2e-search");
    let s = env.attach(80, 24);
    s.wait_for("$");
    // The command line doesn't contain the word; only the output does.
    s.send(b"printf 'nee%s\\n' dle-one; seq 1 60\r");
    s.wait_for("60");
    // Ctrl+S s, type, Enter: search mode jumps to the match above and scrolls it into view.
    s.send(b"\x13s");
    s.wait_for("find:");
    s.send(b"needle\r");
    let text = s.wait_for("SCROLL:");
    assert!(text.lines().any(|l| unframe(l) == "needle-one"), "the match is on screen:\n{text}");
    assert!(text.contains(" SEARCH "), "{text}");
    // Ctrl+C goes back to the bottom and to normal mode.
    s.send(b"\x03");
    s.wait_until("back at the bottom", |t| !t.contains("SCROLL:") && t.contains("g lock"));
}

#[test]
fn sync_move_tab_and_edit_scrollback() {
    let mut env = Env::new("e2e-more");
    // A fake editor: shows the first line of the file it got, waits for a line, then exits.
    let editor = env.root.join("show-editor");
    fs::write(&editor, "#!/bin/sh\necho \"FIRST: $(head -n 1 \"$1\")\"\nread line\n").unwrap();
    Command::new("chmod").arg("755").arg(&editor).status().unwrap();
    env.set("TOS_EDITOR", &editor.display().to_string());
    let s = env.attach(100, 30);
    s.wait_for("$");
    let screen = |id: u64| env.tos(&["dump-screen", "-p", &id.to_string()]);

    // Ctrl+T s syncs the tab: typing goes to both panes.
    s.send(b"\x10r");
    wait("two panes", || (env.panes().len() == 2).then_some(()));
    s.send(b"\x14s");
    s.wait_for("(SYNC)");
    s.send(b"echo both-$((1+1))\r");
    wait("both panes ran it", || (screen(1).contains("both-2") && screen(2).contains("both-2")).then_some(()));
    s.send(b"\x14s");
    s.wait_until("sync off", |t| !t.contains("(SYNC)"));

    // Alt+O moves the tab right (wrapping to the front), Ctrl+T Tab goes back to the last tab.
    s.send(b"\x14n");
    s.wait_for(" 2 ");
    s.send(b"\x1bo");
    let tab_of = |id: u64| env.panes().iter().find(|p| p["id"] == id).map(|p| p["tab"].as_u64().unwrap());
    wait("the new tab moved to the front", || (tab_of(3) == Some(1)).then_some(()));
    s.send(b"\x14\t");
    wait("back on the old tab", || (tab_of(env.focused()) == Some(2)).then_some(()));
    s.send(b"\x1b");

    // Ctrl+S e opens the focused pane's scrollback in the editor, in the pane's place; it comes back after.
    let focused = env.focused();
    s.send(b"\x13e");
    s.wait_for("FIRST: $ echo both-$((1+1))");
    s.wait_for("┌ scrollback ");
    s.send(b"\r");
    wait("the pane is back", || (env.focused() == focused).then_some(()));
    s.wait_until("editor gone", |t| !t.contains("FIRST:"));
}

#[test]
fn tabs_are_named_after_the_working_folder() {
    let mut env = Env::new("e2e-names");
    let home = env.root.join("home");
    let proj = home.join("proj");
    fs::create_dir_all(&proj).unwrap();
    env.set("HOME", home.to_str().unwrap());
    let s = env.attach(100, 30);
    s.wait_for("$");
    s.send(format!("cd {}\r", proj.display()).as_bytes());
    s.wait_for(" 1 proj ");
    // The frame follows the running program. `cat` starts two seconds after the last output and prints
    // nothing, so the frame must update without any output to trigger it. The tab keeps the folder.
    // Two seconds, not less: a slow CI runner once missed the "sleep" frame in half a second.
    s.send(b"sleep 2; cat\r");
    s.wait_for("┌ sleep ");
    s.wait_for("┌ cat ");
    s.wait_for(" 1 proj ");
    s.send(b"\x04");
    s.wait_for("┌ dash ");
    s.send(b"cd\r");
    s.wait_for(" 1 ~ ");
    // A named tab keeps its name when the folder changes; removing the name follows the folder again.
    s.send(b"\x14rwork\r");
    s.wait_for(" 1 work ");
    s.send(format!("cd {}; echo mo''ved\r", proj.display()).as_bytes());
    s.wait_for("moved");
    s.wait_for(" 1 work ");
    env.tos(&["action", "undo-rename-tab"]);
    s.wait_for(" 1 proj ");
}

#[test]
fn sessions_come_back_after_kill() {
    let env = Env::new("e2e-persist");
    let proj = env.root.join("proj");
    let files = env.root.join("files");
    fs::create_dir_all(&proj).unwrap();
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("a.txt"), "a").unwrap();
    fs::write(files.join("b.txt"), "b").unwrap();
    let s = env.attach(100, 30);
    s.wait_for("$");
    // Tab 1: a shell in proj, and a pane running `sleep`; renamed "work".
    s.send(format!("cd {}\r", proj.display()).as_bytes());
    s.send(b"\x10r");
    wait("two panes", || (env.panes().len() == 2).then_some(()));
    s.send(b"sleep 300\r");
    s.wait_for("┌ sleep ");
    s.send(b"\x14rwork\r");
    // Tab 2: a finder with b.txt selected (opened as if from inside the session, so it doesn't attach).
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    s.wait_for("a.txt");
    s.send(b"j");
    s.wait_for("┌ b.txt ");

    env.tos(&["kill"]);
    s.wait_exit();
    let ls = env.tos(&["ls"]);
    assert!(ls.contains("e2e-persist (EXITED - attach to restore)"), "{ls}");

    // Attaching brings it back: tabs, names, folders, the finder's selection, and the command at the prompt.
    // The finder tab stays first, without a number.
    let s = env.attach(100, 30);
    s.wait_for(" finder ×   1 work ");
    s.wait_for("┌ b.txt ");
    let panes = env.panes();
    // The finder is two panes, its file list and its preview, linked again.
    let kinds: Vec<_> = panes.iter().map(|p| p["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["finder", "preview", "terminal", "terminal"], "{panes:?}");
    // The kernel gives the real path: on macOS the temp folder's /var is /private/var.
    assert_eq!(panes[2]["cwd"].as_str(), Some(proj.canonicalize().unwrap().to_str().unwrap()));
    let second = panes[3]["id"].as_u64().unwrap().to_string();
    wait("sleep typed, not run", || env.tos(&["dump-screen", "-p", &second]).contains("$ sleep 300").then_some(()));
    assert_eq!(panes[3]["title"].as_str(), Some("dash"), "the shell, not sleep, is running");

    // `tos delete` refuses a running session without --force, then forgets it.
    let out = Command::new(TOS)
        .args(["-s", &env.session, "delete"])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .output()
        .unwrap();
    assert!(!out.status.success());
    env.tos(&["delete", "--force"]);
    s.wait_exit();
    wait("forgotten", || env.tos(&["ls"]).contains("no sessions").then_some(()));
}

/// Finder tabs stay on the left without numbers, a new one after those already there; other tabs count from 1.
#[test]
fn finder_tabs_stay_left() {
    let env = Env::new("e2e-finder-tabs");
    for d in ["one", "two"] {
        fs::create_dir(env.root.join(d)).unwrap();
    }
    let s = env.attach(120, 30);
    s.wait_for("$");
    let bar = |want: &str| s.wait_until(want, |t| t.lines().next().is_some_and(|l| l.starts_with(want)));
    let active = || {
        let tabs = json(&env.tos(&["action", "list-tabs", "-j"]));
        let tab = tabs.as_array().unwrap().iter().find(|t| t["active"] == true).cloned().unwrap();
        (tab["position"].as_u64().unwrap(), tab["name"].as_str().unwrap().to_owned())
    };

    // Two shell tabs, in one and two.
    s.send(format!("cd {}\r", env.root.join("one").display()).as_bytes());
    bar(" 1 one × ");
    s.send(b"\x14n");
    s.send(format!("cd {}\r", env.root.join("two").display()).as_bytes());
    bar(" 1 one ×   2 two × ");

    // Ctrl+T f opens a finder on two at the far left; the numbers start after it.
    s.send(b"\x14f");
    bar(" finder ×   1 one ×   2 two × ");
    // Ctrl+T 1 goes to the tab numbered 1. A second finder from there goes after the first, and both show
    // their folder.
    s.send(b"\x141");
    wait("on one", || (active() == (1, "one".to_owned())).then_some(()));
    s.send(b"\x14f");
    bar(" finder: two ×   finder: one ×   1 one ×   2 two × ");
    assert_eq!(active(), (1, "finder: one".to_owned()), "positions count the finders");

    // go-to-tab N uses the numbers on the bar.
    env.tos(&["action", "go-to-tab", "2"]);
    wait("on two", || (active() == (3, "two".to_owned())).then_some(()));
    let out = env.run(&["-s", &env.session, "action", "go-to-tab", "3"]);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && err.contains("no tab 3 (there are 2 numbered tabs"), "{err}");

    // Alt+I moves two left, then wraps to the end of the numbered tabs rather than passing the finders.
    s.send(b"\x1bi");
    bar(" finder: two ×   finder: one ×   1 two ×   2 one × ");
    s.send(b"\x1bi");
    bar(" finder: two ×   finder: one ×   1 one ×   2 two × ");

    // Ctrl+T 0 goes to the first finder.
    s.send(b"\x140");
    wait("on the first finder", || (active() == (0, "finder: two".to_owned())).then_some(()));
}

/// Programs in a pane see the real terminal's cell size, so tools like chafa keep images in shape.
#[test]
fn panes_get_the_terminal_cell_size() {
    let mut env = Env::new("e2e-cell");
    env.set("TOS_IMAGES", "blocks");
    env.cell = (10, 21);
    let s = env.attach(100, 30);
    s.wait_for("$");
    let pane = &env.panes()[0];
    let (cols, rows) = (pane["cols"].as_u64().unwrap(), pane["rows"].as_u64().unwrap());
    // `CSI 14 t` asks for the text area in pixels; the answer comes back as typed input, echoed as `^[[4;…t`.
    s.send(b"printf '\\033[14t'\r");
    s.wait_for(&format!("[4;{};{}t", rows * 21, cols * 10));
}

/// A program that asks for the kitty keyboard protocol tells Shift+Enter from Enter; without it, Shift+Enter is
/// an Enter. Plan: docs/plans/2026-11-17-kitty-keys-to-programs.md.
#[test]
fn kitty_keys_reach_programs_that_ask() {
    let mut env = Env::new("e2e-kitty-keys");
    env.kitty_keys = true;
    let s = env.attach(100, 30);
    s.wait_for("$");
    // The program pushes flag 1, asks for its flags, then shows the next 12 bytes it reads: the answer and the key.
    // The quotes split `ready` and `got:` so the typed command doesn't match them.
    s.send(
        b"stty -icanon -echo -icrnl; printf '\\033[>1u\\033[?u'; echo re''ady; printf 'go''t:'; \
          dd bs=1 count=12 2>/dev/null | cat -v; echo; printf '\\033[<u'; stty sane\r",
    );
    s.wait_for("ready");
    s.send(b"\x1b[13;2u");
    s.wait_for("got:^[[?1u^[[13;2u");
    // The flags were popped above, so Shift+Enter arrives as Enter.
    s.send(b"stty -icanon -echo -icrnl; echo st''ep2; printf 'go''t2:'; dd bs=1 count=1 2>/dev/null | cat -v; echo; stty sane\r");
    s.wait_for("step2");
    s.send(b"\x1b[13;2u");
    s.wait_for("got2:^M");
}

#[test]
fn zellij_session_commands() {
    let env = Env::new("e2e-zj");
    let ls = || env.ok(&["list-sessions"]);
    let short = |extra: &[&str]| -> Vec<String> {
        let args: Vec<&str> = ["ls", "-s"].iter().chain(extra).copied().collect();
        env.ok(&args).lines().map(str::to_owned).collect()
    };

    // `attach -b NAME` and `a --create-background NAME` start sessions without attaching.
    env.ok(&["attach", "-b", "zj-a"]);
    env.ok(&["a", "--create-background", "zj-b"]);
    assert_eq!(short(&[]), ["zj-a", "zj-b"]);
    assert_eq!(short(&["-r"]), ["zj-b", "zj-a"]);
    let out = Command::new(TOS)
        .args(["ls"])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", "zj-b")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains("zj-b [1 tabs, 0 attached] (current)"));

    // Two tabs in zj-a; `kill-session NAME` keeps the layout, and `attach -b` brings both tabs back.
    env.ok(&["action", "-s", "zj-a", "new-tab"]);
    env.ok(&["kill-session", "zj-a"]);
    wait("zj-a exited", || ls().contains("zj-a (EXITED - attach to restore)").then_some(()));
    env.ok(&["attach", "-b", "zj-a"]);
    assert!(ls().contains("zj-a [2 tabs"), "{}", ls());
    // `--forget` starts it fresh instead.
    env.ok(&["k", "zj-a"]);
    wait("zj-a exited", || ls().contains("zj-a (EXITED").then_some(()));
    env.ok(&["attach", "-b", "--forget", "zj-a"]);
    assert!(ls().contains("zj-a [1 tabs"), "{}", ls());

    // `-f` runs a restored command instead of only typing it.
    env.ok(&["ac", "-s", "zj-b", "new-tab", "--", "sleep", "300"]);
    env.ok(&["kill-session", "zj-b"]);
    wait("zj-b exited", || ls().contains("zj-b (EXITED").then_some(()));
    env.ok(&["attach", "-b", "-f", "zj-b"]);
    wait("sleep running again", || {
        let panes: Vec<serde_json::Value> = serde_json::from_str(&env.ok(&["list-panes", "-s", "zj-b", "-j"])).unwrap();
        panes.iter().any(|p| p["title"] == "sleep").then_some(())
    });

    // `kill-all-sessions -y` ends both and keeps their layouts.
    env.ok(&["ka", "-y"]);
    wait("both exited", || (ls().matches("(EXITED").count() == 2).then_some(()));
    // Without `-y` it asks, and anything but y keeps the sessions (here stdin is empty: no).
    env.ok(&["attach", "-b", "zj-a"]);
    let out = env.ok(&["kill-all-sessions"]);
    assert!(out.contains("End zj-a"), "{out}");
    assert!(ls().contains("zj-a ["), "still running: {}", ls());

    // `delete-all-sessions -y` forgets exited sessions only; `-f` also ends and forgets running ones.
    let out = env.ok(&["da", "-y"]);
    assert!(out.contains("still running: zj-a"), "{out}");
    assert_eq!(short(&[]), ["zj-a"]);
    env.ok(&["delete-all-sessions", "-y", "-f"]);
    wait("all gone", || (ls().trim() == "no sessions").then_some(()));

    // `delete-session NAME` and `d -f NAME`.
    env.ok(&["attach", "-b", "zj-c"]);
    assert!(!env.run(&["delete-session", "zj-c"]).status.success(), "refuses a running session");
    env.ok(&["d", "-f", "zj-c"]);
    wait("zj-c gone", || (ls().trim() == "no sessions").then_some(()));
}

/// Parses JSON output from `tos`.
fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("not JSON ({e}): {text}"))
}

/// zellij's tab actions: ids, names, lists, going to, renaming, moving, syncing and closing tabs.
#[test]
fn zellij_tab_actions() {
    let env = Env::new("e2e-tab-actions");
    env.tos(&["start"]);
    // new-tab prints the new tab's id; list-tabs prints zellij's columns.
    let two: u32 = env.tos(&["action", "new-tab", "-n", "two"]).trim().parse().expect("a tab id");
    let three: u32 = env.tos(&["action", "new-tab", "--name", "three"]).trim().parse().unwrap();
    let text = env.tos(&["action", "list-tabs"]);
    assert!(text.starts_with("TAB_ID  POSITION  NAME\n"), "{text}");
    assert!(text.contains(&format!("{two}  1  two")), "{text}");
    assert_eq!(env.tos(&["action", "query-tab-names"]).lines().skip(1).collect::<Vec<_>>(), ["two", "three"]);
    let tabs = json(&env.tos(&["action", "list-tabs", "-j"]));
    for field in ["tab_id", "position", "name", "active", "is_fullscreen_active", "is_sync_panes_active"] {
        assert!(tabs[0].get(field).is_some(), "list-tabs -j lacks {field}: {tabs}");
    }
    assert_eq!(tabs[2]["active"], true, "the newest tab is active");
    // Going to tabs by id and by name, and current-tab-info.
    env.tos(&["action", "go-to-tab-by-id", &two.to_string()]);
    assert_eq!(json(&env.tos(&["action", "current-tab-info", "-j"]))["name"], "two");
    env.tos(&["action", "go-to-tab-name", "three"]);
    assert_eq!(json(&env.tos(&["action", "current-tab-info", "-j"]))["tab_id"], three);
    assert!(
        Command::new(TOS)
            .args(["-s", &env.session, "action", "go-to-tab-name", "nope"])
            .envs(env.vars.iter().map(|(k, v)| (k, v)))
            .output()
            .unwrap()
            .status
            .code()
            != Some(0)
    );
    env.tos(&["action", "go-to-tab-name", "-c", "made"]);
    assert_eq!(json(&env.tos(&["action", "current-tab-info", "-j"]))["name"], "made");
    // Renaming by id, and undoing it (the name follows the program again).
    env.tos(&["action", "rename-tab-by-id", &two.to_string(), "renamed"]);
    assert!(env.tos(&["action", "query-tab-names"]).contains("renamed"));
    env.tos(&["action", "undo-rename-tab", "-t", &two.to_string()]);
    assert!(!env.tos(&["action", "query-tab-names"]).contains("renamed"));
    // Moving a tab by id keeps the active tab active; sync by id.
    env.tos(&["action", "move-tab", "left", "-t", &three.to_string()]);
    let tabs = json(&env.tos(&["action", "list-tabs", "-j"]));
    let pos = |id: u32| tabs.as_array().unwrap().iter().find(|t| t["tab_id"] == id).unwrap()["position"].clone();
    assert_eq!(pos(three), 1, "{tabs}");
    assert_eq!(json(&env.tos(&["action", "current-tab-info", "-j"]))["name"], "made");
    env.tos(&["action", "toggle-active-sync-tab", "-t", &three.to_string()]);
    let tabs = json(&env.tos(&["action", "list-tabs", "-j"]));
    assert_eq!(tabs.as_array().unwrap().iter().find(|t| t["tab_id"] == three).unwrap()["is_sync_panes_active"], true);
    // Next and previous wrap around; closing by id.
    env.tos(&["action", "go-to-next-tab"]);
    assert_eq!(json(&env.tos(&["action", "current-tab-info", "-j"]))["position"], 0);
    env.tos(&["action", "go-to-previous-tab"]);
    assert_eq!(json(&env.tos(&["action", "current-tab-info", "-j"]))["name"], "made");
    env.tos(&["action", "close-tab-by-id", &three.to_string()]);
    env.tos(&["action", "close-tab"]);
    assert_eq!(json(&env.tos(&["action", "list-tabs", "-j"])).as_array().unwrap().len(), 2);
}

/// zellij's pane actions: new-pane and run print ids; list-panes has zellij's fields; focus, rename,
/// fullscreen, colours, edit and close work by id.
#[test]
fn zellij_pane_actions() {
    let mut env = Env::new("e2e-panes");
    let editor = env.root.join("editor.sh");
    let args = env.root.join("editor-args");
    fs::write(&editor, format!("#!/bin/sh\necho \"$@\" > {}\nsleep 300\n", args.display())).unwrap();
    Command::new("chmod").arg("755").arg(&editor).status().unwrap();
    env.set("TOS_EDITOR", editor.to_str().unwrap());
    let s = env.attach(120, 40);
    s.wait_for("$");
    let first = env.focused();
    let side = env.tos(&["action", "new-pane", "-d", "right", "-n", "side", "--", "sleep", "300"]);
    let side_id: u64 = side.trim().strip_prefix("terminal_").expect("terminal_N").parse().unwrap();
    s.wait_for("┌ side ");
    let ran = Command::new(TOS)
        .args(["-s", &env.session, "run", "-d", "down", "--", "sleep", "301"])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&ran.stdout).trim().starts_with("terminal_"), "{ran:?}");
    // zellij's text columns and JSON fields.
    let text = env.tos(&["action", "list-panes", "-c"]);
    assert!(text.starts_with("PANE_ID  TYPE  TITLE  COMMAND  CWD\n"), "{text}");
    assert!(text.contains(&format!("terminal_{side_id}  terminal")), "{text}");
    let panes = json(&env.tos(&["action", "list-panes", "-j"]));
    let pane = panes.as_array().unwrap().iter().find(|p| p["id"] == side_id).unwrap().clone();
    for field in
        ["is_plugin", "is_focused", "title", "tab_id", "tab_name", "pane_command", "pane_cwd", "terminal_command"]
    {
        assert!(pane.get(field).is_some(), "list-panes -j lacks {field}: {pane}");
    }
    assert_eq!(pane["terminal_command"], "sleep 300");
    // Focus by id (bare and terminal_N), rename and undo, fullscreen by id.
    env.tos(&["action", "focus-pane-id", &first.to_string()]);
    assert_eq!(env.focused(), first);
    env.tos(&["action", "focus-pane-id", &format!("terminal_{side_id}")]);
    assert_eq!(env.focused(), side_id);
    env.tos(&["action", "rename-pane", "-p", &first.to_string(), "main-shell"]);
    s.wait_for("┌ main-shell ");
    env.tos(&["action", "undo-rename-pane", "-p", &first.to_string()]);
    wait("name gone", || (!s.text().contains("main-shell")).then_some(()));
    env.tos(&["action", "toggle-fullscreen", "-p", &first.to_string()]);
    let panes = json(&env.tos(&["action", "list-panes", "-j"]));
    assert!(panes.as_array().unwrap().iter().any(|p| p["id"] == first && p["is_fullscreen"] == true), "{panes}");
    env.tos(&["action", "toggle-fullscreen"]);
    // Colours, as zellij writes them.
    env.tos(&["action", "set-pane-color", "-p", &first.to_string(), "--bg", "rgb:10/20/30"]);
    let colour = |env: &Env| {
        json(&env.tos(&["action", "list-panes", "-j"])).as_array().unwrap().iter().find(|p| p["id"] == first).unwrap()
            ["default_bg"]
            .clone()
    };
    assert_eq!(colour(&env), "#102030");
    env.tos(&["action", "set-pane-color", "-p", &first.to_string(), "--reset"]);
    assert_eq!(colour(&env), serde_json::Value::Null);
    // edit opens the editor at a line, in a new pane.
    let file = env.root.join("notes.txt");
    fs::write(&file, "a\nb\nc\n").unwrap();
    let edited = env.tos(&["action", "edit", "-l", "3", file.to_str().unwrap()]);
    assert!(edited.trim().starts_with("terminal_"), "{edited}");
    let got = wait("editor started", || fs::read_to_string(&args).ok().filter(|a| !a.is_empty()));
    assert_eq!(got.trim(), format!("+3 {}", file.display()));
    // Close by id.
    env.tos(&["action", "close-pane", "-p", &format!("terminal_{side_id}")]);
    assert!(!json(&env.tos(&["action", "list-panes", "-j"])).as_array().unwrap().iter().any(|p| p["id"] == side_id));
}

/// zellij's input, scrolling and session actions.
#[test]
fn zellij_input_and_session_actions() {
    let env = Env::new("e2e-input");
    let s = env.attach(100, 30);
    s.wait_for("$");
    let id = env.focused().to_string();
    // write-chars and send-keys; write takes bytes ("echo bytes" and Enter); paste.
    env.tos(&["action", "write-chars", "echo one"]);
    env.tos(&["action", "send-keys", "Enter"]);
    s.wait_for("one");
    env.tos(&["action", "write", "-p", &id, "101", "99", "104", "111", "32", "98", "121", "116", "101", "115", "13"]);
    s.wait_for("bytes");
    env.tos(&["action", "paste", "echo pasted"]);
    env.tos(&["action", "send-keys", "Enter"]);
    s.wait_for("pasted");
    // dump-screen: to a file, and with colours.
    let out = env.root.join("screen.txt");
    env.tos(&["action", "dump-screen", "--path", out.to_str().unwrap()]);
    assert!(fs::read_to_string(&out).unwrap().contains("bytes"));
    env.tos(&["action", "write-chars", "--enter", "printf '\\033[31mred\\033[0m\\n'"]);
    s.wait_for("red");
    assert!(env.tos(&["action", "dump-screen", "-a"]).contains("\x1b[0;31mred"));
    // Scrolling shows in the frame; clear empties the pane.
    env.tos(&["action", "write-chars", "--enter", "seq 1 200"]);
    s.wait_for("200");
    env.tos(&["action", "scroll-to-top"]);
    s.wait_for("SCROLL:");
    env.tos(&["action", "scroll-to-bottom"]);
    wait("back at the bottom", || (!s.text().contains("SCROLL:")).then_some(()));
    env.tos(&["action", "clear"]);
    wait("cleared", || (!env.tos(&["action", "dump-screen"]).contains("200")).then_some(()));
    // switch-mode shows in the status bar.
    env.tos(&["action", "switch-mode", "locked"]);
    s.wait_for("LOCKED");
    env.tos(&["action", "switch-mode", "normal"]);
    // list-clients shows the attached client.
    let clients = env.tos(&["action", "list-clients"]);
    assert!(clients.starts_with("CLIENT_ID  PANE_ID  RUNNING_COMMAND\n") && clients.lines().count() == 2, "{clients}");
    // save-session writes the saved layout; dump-layout prints it.
    env.tos(&["action", "save-session"]);
    assert!(env.root.join(format!("state/sessions/{}.json", env.session)).exists());
    assert!(json(&env.tos(&["action", "dump-layout"]))["tabs"].is_array());
    // rename-session: the session answers under its new name; detach ends the client.
    let new = format!("{}-renamed", env.session);
    env.tos(&["action", "rename-session", &new]);
    let ls = env.tos(&["ls"]);
    assert!(ls.contains(&format!("{new} [")), "{ls}");
    let detach = Command::new(TOS)
        .args(["-s", &new, "action", "detach"])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .output()
        .unwrap();
    assert!(detach.status.success(), "{detach:?}");
    s.wait_exit();
    let _ = Command::new(TOS).args(["-s", &new, "kill"]).envs(env.vars.iter().map(|(k, v)| (k, v))).output();
}

/// A `tos subscribe` running in the background; its output lines are collected.
struct Subscriber {
    child: std::process::Child,
    lines: Arc<Mutex<Vec<String>>>,
}

impl Subscriber {
    fn start(env: &Env, args: &[&str]) -> Subscriber {
        use std::io::BufRead;
        let mut child = Command::new(TOS)
            .args(["-s", &env.session, "subscribe"])
            .args(args)
            .envs(env.vars.iter().map(|(k, v)| (k, v)))
            .env_remove("TOS_SESSION")
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let out = child.stdout.take().unwrap();
        let lines = Arc::new(Mutex::new(Vec::new()));
        let sink = lines.clone();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                sink.lock().unwrap().push(line);
            }
        });
        Subscriber { child, lines }
    }

    /// Waits for a line containing `needle`, and returns it.
    fn wait_for(&self, needle: &str) -> String {
        wait(needle, || self.lines.lock().unwrap().iter().find(|l| l.contains(needle)).cloned())
    }

    /// Waits for a JSON event with these fields.
    fn wait_event(&self, fields: serde_json::Value) -> serde_json::Value {
        wait(&fields.to_string(), || {
            self.lines
                .lock()
                .unwrap()
                .iter()
                .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
                .find(|e| fields.as_object().unwrap().iter().all(|(k, v)| &e[k] == v))
        })
    }
}

impl Drop for Subscriber {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// `tos subscribe`: session events as JSON lines, and a pane's text as it changes.
#[test]
fn subscribe_reports_events() {
    let env = Env::new("e2e-subscribe");
    env.tos(&["start"]);
    let first = env.focused().to_string();
    // The first delivery is the subscribed pane's text, so once it arrives, events are flowing.
    let events = Subscriber::start(&env, &["-f", "json", "-p", &first]);
    events.wait_event(serde_json::json!({"event": "pane_text"}));
    let tab: u64 = env.tos(&["action", "new-tab", "-n", "two"]).trim().parse().unwrap();
    events.wait_event(serde_json::json!({"event": "tab_opened", "tab_id": tab, "name": "two"}));
    events.wait_event(serde_json::json!({"event": "tab_focused", "tab_id": tab}));
    env.tos(&["action", "rename-tab", "renamed"]);
    events.wait_event(serde_json::json!({"event": "tab_renamed", "tab_id": tab, "name": "renamed"}));
    // A pane that exits reports its exit status.
    let pane = env.tos(&["action", "new-pane", "--", "sh", "-c", "sleep 0.5; exit 3"]);
    let id: u64 = pane.trim().strip_prefix("terminal_").unwrap().parse().unwrap();
    events.wait_event(serde_json::json!({"event": "pane_opened", "pane_id": id}));
    events.wait_event(serde_json::json!({"event": "pane_closed", "pane_id": id, "exit_status": 3}));
    env.tos(&["action", "switch-mode", "locked"]);
    events.wait_event(serde_json::json!({"event": "mode_changed", "mode": "locked"}));
    env.tos(&["action", "switch-mode", "normal"]);
    env.tos(&["action", "close-tab"]);
    events.wait_event(serde_json::json!({"event": "tab_closed", "tab_id": tab}));
    // Raw format: the pane's text, printed when it changes.
    let text = Subscriber::start(&env, &["-p", &format!("terminal_{first}")]);
    env.tos(&["action", "write-chars", "-p", &first, "--enter", "echo hello-sub"]);
    text.wait_for("hello-sub");
    // A pane that doesn't exist is an error.
    let bad = env.run(&["-s", &env.session, "subscribe", "-p", "999"]);
    assert!(!bad.status.success() && String::from_utf8_lossy(&bad.stderr).contains("no pane 999"), "{bad:?}");
}

/// Status-bar text from extensions: segments by id, expiry, clearing, and clicks reported to subscribers.
#[test]
fn status_segments() {
    let env = Env::new("e2e-status");
    let s = env.attach(100, 30);
    s.wait_for("$");
    let first = env.focused().to_string();
    let events = Subscriber::start(&env, &["-f", "json", "-p", &first]);
    events.wait_event(serde_json::json!({"event": "pane_text"}));
    env.tos(&["action", "set-status", "--id", "prbot", "PR #487 needs review"]);
    env.tos(&["action", "set-status", "--id", "clock", "12:00"]);
    let bottom = |s: &Screen| s.text().lines().last().unwrap_or_default().to_owned();
    wait("both segments", || {
        (bottom(&s).contains("PR #487 needs review") && bottom(&s).contains("12:00")).then_some(())
    });
    // Setting an id again replaces its text, in place.
    env.tos(&["action", "set-status", "--id", "prbot", "PR #490 too"]);
    wait("replaced", || {
        let b = bottom(&s);
        (b.contains("PR #490 too") && !b.contains("#487") && b.find("#490") < b.find("12:00")).then_some(())
    });
    // A click on a segment reaches subscribers with the segment's id.
    let line = bottom(&s);
    let x = line[..line.find("12:00").unwrap()].chars().count() as u16;
    s.send(&click(x, 29));
    events.wait_event(serde_json::json!({"event": "status_clicked", "id": "clock", "button": "left"}));
    // --ttl expires a segment; clear-status removes one, or all.
    env.tos(&["action", "set-status", "--id", "brief", "--ttl", "1", "gone soon"]);
    s.wait_for("gone soon");
    wait("expired", || (!bottom(&s).contains("gone soon")).then_some(()));
    env.tos(&["action", "clear-status", "--id", "clock"]);
    wait("clock cleared", || (!bottom(&s).contains("12:00")).then_some(()));
    env.tos(&["action", "clear-status"]);
    wait("all cleared", || (!bottom(&s).contains("PR #490")).then_some(()));
}

/// `switch-session` moves the attached client to another session; `tos watch` shows a session read-only.
#[test]
fn switch_session_and_watch() {
    let env = Env::new("e2e-switch");
    let other = format!("{}-other", env.session);
    let s = env.attach(100, 30);
    s.wait_for("$");
    env.tos(&["action", "switch-session", &other]);
    wait("switched", || {
        let ls = env.tos(&["ls"]);
        (ls.contains(&format!("{other} [1 tabs, 1 attached]"))
            && ls.contains(&format!("{} [1 tabs, 0 attached]", env.session)))
        .then_some(())
    });
    s.wait_for("$");
    // A watcher sees the session, can't type into it, and doesn't change its size.
    let size =
        |env: &Env| json(&env.ok(&["-s", &other, "action", "current-tab-info", "-j"]))["viewport_columns"].clone();
    let before = size(&env);
    let w = Screen::spawn(&env, &["watch", &other], 60, 20);
    w.wait_for("WATCH");
    w.wait_for("read-only");
    w.send(b"echo typed-by-watcher\r");
    sleep(Duration::from_millis(500));
    assert!(!env.ok(&["-s", &other, "dump-screen"]).contains("typed-by-watcher"));
    assert_eq!(size(&env), before, "the watcher's size doesn't change the layout");
    // The attached client can still type, and the watcher sees it.
    s.send(b"echo from-the-owner\r");
    w.wait_for("from-the-owner");
    w.send(b"q");
    w.wait_exit();
    assert!(env.ok(&["ls"]).contains(&format!("{other} [1 tabs, 1 attached]")));
}

/// Copies a program that a test goes on to start. With `cp`, not `fs::copy`: while this process has a file open
/// for writing, a child process that another test's thread starts holds it open too, until it becomes its own
/// program, and starting the file in that moment fails with "Text file busy". `cp` has it open in its own
/// process only, and has ended by the time this returns (docs/findings/2026-12-26-e2e-test-races.md).
fn copy_program(from: impl AsRef<Path>, to: impl AsRef<Path>) {
    let (from, to) = (from.as_ref(), to.as_ref());
    let status = Command::new("cp").arg(from).arg(to).status().unwrap();
    assert!(status.success(), "cp {} {}", from.display(), to.display());
}

/// A session whose own copy of `tos` the test can replace. Returns the copy, `<root>/bin/tos`, and `<root>/later`,
/// an empty folder at the front of the session's PATH: a `tos` put there later is the one found by name.
fn env_with_its_own_program(session: &str) -> (Env, PathBuf, PathBuf) {
    let mut env = Env::new(session);
    let (bin, later) = (env.root.join("bin"), env.root.join("later"));
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(&later).unwrap();
    copy_program(TOS, bin.join("tos"));
    env.set("PATH", &format!("{}:{}", later.display(), std::env::var("PATH").unwrap_or_default()));
    (env, bin.join("tos"), later)
}

/// Puts a new file under the program's name, as a build and the installer do (copy, then rename over it). The
/// file a running `tos` started from is then gone, and Linux gives its path as `<path> (deleted)`.
fn replace_program(program: &Path) {
    let new = program.with_file_name(".tos.new");
    copy_program(TOS, &new);
    fs::rename(&new, program).unwrap();
}

/// A session's server still opens a docs pane after its program file is replaced: it starts the viewer from the
/// path it started from itself, and from the `tos` on PATH once no file has that path.
/// Plan: docs/plans/2026-12-24-replaced-program-file.md.
#[test]
fn docs_pane_opens_after_the_program_file_is_replaced() {
    let (env, program, later) = env_with_its_own_program("e2e-replaced");
    let s = Screen::spawn_program(&env, &program, &["-s", &env.session, "attach"], 100, 30);
    s.wait_for("$");
    let docs = || env.panes().into_iter().find(|p| p["kind"] == "docs");

    replace_program(&program);
    env.tos(&["action", "toggle-docs"]);
    let pane = wait("the docs pane, from the new file", docs);
    let command = pane["terminal_command"].as_str().unwrap();
    assert!(command.starts_with(&format!("{} docs --list ", program.display())), "{command}");

    // The file gone for good, as when a later `tos update` removes the version's folder.
    env.tos(&["action", "toggle-docs"]);
    wait("the docs pane to close", || docs().is_none().then_some(()));
    fs::remove_file(&program).unwrap();
    std::os::unix::fs::symlink(TOS, later.join("tos")).unwrap();
    env.tos(&["action", "toggle-docs"]);
    let pane = wait("the docs pane, from the tos on PATH", docs);
    let command = pane["terminal_command"].as_str().unwrap();
    assert!(command.starts_with("tos docs --list "), "{command}");
    s.wait_for("docs · 0");
}

/// An attached client still starts the session it is switched to after its program file is replaced.
#[test]
fn switch_session_starts_one_after_the_program_file_is_replaced() {
    let (env, program, later) = env_with_its_own_program("e2e-replaced-switch");
    let s = Screen::spawn_program(&env, &program, &["-s", &env.session, "attach"], 100, 30);
    s.wait_for("$");
    let attached = |session: &str| {
        let line = format!("{session} [1 tabs, 1 attached]");
        wait(&line, || env.ok(&["ls"]).contains(&line).then_some(()));
    };

    replace_program(&program);
    let second = format!("{}-2", env.session);
    env.tos(&["action", "switch-session", &second]);
    attached(&second);

    fs::remove_file(&program).unwrap();
    std::os::unix::fs::symlink(TOS, later.join("tos")).unwrap();
    let third = format!("{}-3", env.session);
    env.ok(&["-s", &second, "action", "switch-session", &third]);
    attached(&third);
    s.wait_for("$");
}

/// `tos restart`, typed in a pane, ends the session and brings it back in the same terminal: the server and the
/// attached client are then the `tos` that was typed, not the one the session started from, and the tabs and
/// panes are restored. Plan: docs/plans/2026-12-27-restart-session-from-inside.md.
#[test]
fn restart_from_inside_comes_back_as_the_new_program() {
    // The session starts from its own copy of the program, standing for the version before an update.
    let (env, old_program, _later) = env_with_its_own_program("e2e-restart");
    let s = Screen::spawn_program(&env, &old_program, &["-s", &env.session, "attach"], 100, 30);
    s.wait_for("$");
    s.send(b"\x14rwork\r");
    s.wait_for(" 1 work ");
    let note = env.sock.join(format!("{}.restart", env.session));
    // The program the session's server runs, read from the docs viewer it starts.
    let server_program = || {
        env.tos(&["action", "toggle-docs"]);
        let pane = wait("the docs pane", || env.panes().into_iter().find(|p| p["kind"] == "docs"));
        env.tos(&["action", "toggle-docs"]);
        wait("the docs pane to close", || env.panes().iter().all(|p| p["kind"] != "docs").then_some(()));
        pane["terminal_command"].as_str().unwrap().split(" docs --list ").next().unwrap().to_owned()
    };
    assert_eq!(server_program(), old_program.to_str().unwrap());

    // In the pane: this build's `tos`, standing for the newly installed one. The shell's output goes with the
    // session, so its absence shows that the session on the screen is a new one.
    s.send(b"echo be''fore\r");
    s.wait_until("before printed", |t| t.lines().any(|l| unframe(l).starts_with("before")));
    s.send(format!("{TOS} restart -y\r").as_bytes());
    let back = |t: &str| t.contains(" 1 work ") && t.contains('$') && !t.contains("before");
    s.wait_until("the session back on the same screen", back);
    wait("the restart note removed", || (!note.exists()).then_some(()));
    // The command that was running when the session was saved, `tos restart`, is not typed again.
    assert!(!s.text().contains("restart -y"), "{}", s.text());
    assert_eq!(server_program(), TOS);
    let ls = env.ok(&["ls"]);
    assert!(ls.contains(&format!("{} [1 tabs, 1 attached]", env.session)), "{ls}");

    // From outside the session: the attached terminal comes back too, and the command waits for it.
    s.send(b"echo be''fore\r");
    s.wait_until("before printed again", |t| t.lines().any(|l| unframe(l).starts_with("before")));
    let out = env.tos(&["restart", "-y"]);
    assert_eq!(out.trim(), format!("restarted session '{}'", env.session));
    assert!(!note.exists());
    s.wait_until("the session back again", back);
    wait("attached again", || env.ok(&["ls"]).contains(&format!("{} [1 tabs, 1 attached]", env.session)).then_some(()));

    // A session that isn't running is not started.
    let out = env.run(&["restart", "-y", "e2e-restart-none"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("isn't running"), "{out:?}");
}

/// Keys bound in config.kdl, in zellij's syntax: Run a command, type text; reload-config reports what it
/// skipped, and a broken file keeps the old bindings.
#[test]
fn config_key_bindings() {
    let mut env = Env::new("e2e-keys");
    let config = env.root.join("config.kdl");
    fs::write(
        &config,
        r#"
keybinds clear-defaults=true {
    tab {
        bind "p" { Run "sh" "-c" "echo bound-run; sleep 300" { name "bound"; }; SwitchToMode "Normal"; }
    }
    normal {
        bind "Alt y" { WriteChars "echo from-binding"; Write 13; }
    }
    shared_except "locked" "scroll" "search" "tmux" {
        bind "Ctrl b" { SwitchToMode "tmux"; }
    }
}
"#,
    )
    .unwrap();
    env.set("TOS_CONFIG", config.to_str().unwrap());
    let s = env.attach(100, 30);
    s.wait_for("$");
    // Ctrl+t then p: the bound Run opens a named pane, and the binding switches back to normal mode.
    s.send(b"\x14p");
    s.wait_for("┌ bound ");
    s.wait_for("bound-run");
    s.wait_for("<g> LOCK");
    // Alt+y types into the focused pane.
    env.tos(&["action", "focus-previous-pane"]);
    // A line the command printed (not the echoed command line).
    let printed = |word: &'static str| move |t: &str| t.lines().any(|l| unframe(l).starts_with(word));
    s.send(b"\x1by");
    s.wait_until("from-binding printed", printed("from-binding"));
    // zellij's tmux binding turns tmux mode back on: Ctrl+b, then c opens a tab.
    s.send(b"\x02");
    s.wait_for(" TMUX ");
    s.send(b"c");
    wait("tmux c opened a tab", || env.panes().iter().any(|p| p["tab"] == 2).then_some(()));
    // reload-config lists what it skipped; the bindings it could load still work.
    fs::write(&config, "keybinds {\n  normal {\n    bind \"Alt y\" { WriteChars \"echo reloaded\"; Write 13; }\n    bind \"Alt u\" { ToggleFloatingPanes; }\n  }\n}\n")
        .unwrap();
    let warnings = env.tos(&["action", "reload-config"]);
    assert!(
        warnings.contains("line 4: skipped this binding: tos has no action 'ToggleFloatingPanes' yet"),
        "{warnings}"
    );
    s.send(b"\x1by");
    s.wait_until("reloaded printed", printed("reloaded"));
    // A file that isn't KDL is an error, and the old bindings stay.
    fs::write(&config, "keybinds {\n  normal {\n    bind \"Alt y\" { WriteChars \"never\n").unwrap();
    let broken = env.run(&["-s", &env.session, "action", "reload-config"]);
    assert!(!broken.status.success() && String::from_utf8_lossy(&broken.stderr).contains("line 3"), "{broken:?}");
    s.send(b"\x1by");
    wait("old binding still works", || (s.text().matches("reloaded").count() >= 4).then_some(()));
}

/// docs/examples/exit-watcher.py, the example extension, against a real session: a failing pane puts a
/// warning in the status bar, and clicking it clears it.
#[test]
fn example_extension_runs() {
    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("python3 isn't installed; skipping");
        return;
    }
    let env = Env::new("e2e-example");
    let s = env.attach(100, 30);
    s.wait_for("$");
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/examples/exit-watcher.py");
    let mut child = Command::new("python3")
        .arg(script)
        .arg(&env.session)
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS", TOS)
        .env_remove("TOS_SESSION")
        .spawn()
        .unwrap();
    let bottom = |s: &Screen| s.text().lines().last().unwrap_or_default().to_owned();
    // The extension subscribes in the background, so try until it has seen a failure.
    let shown = (0..10).any(|_| {
        env.tos(&["action", "new-pane", "--", "sh", "-c", "sleep 0.3; exit 2"]);
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(1500) {
            if bottom(&s).contains("exited 2") {
                return true;
            }
            sleep(Duration::from_millis(50));
        }
        false
    });
    assert!(shown, "no warning; the bar shows: {}", bottom(&s));
    let line = bottom(&s);
    let x = line[..line.find("exited 2").unwrap()].chars().count() as u16;
    s.send(&click(x, 29));
    wait("warning cleared", || (!bottom(&s).contains("exited 2")).then_some(()));
    let _ = child.kill();
    let _ = child.wait();
}

/// Opens a finder on a folder holding one picture, with images forced to `protocol`.
fn finder_with_picture(name: &str, protocol: &str) -> (Env, Screen) {
    let img = image::RgbImage::from_fn(200, 100, |x, _| image::Rgb([if x < 100 { 255 } else { 0 }, 0, 128]));
    finder_with_file(name, protocol, &|folder| img.save(folder.join("pic.png")).unwrap(), "200×100")
}

/// Opens a finder on a folder holding the one file `write` puts there, with images forced to `protocol`, and
/// waits for `shown` in its preview's header.
fn finder_with_file(name: &str, protocol: &str, write: &dyn Fn(&Path), shown: &str) -> (Env, Screen) {
    let mut env = Env::new(name);
    env.set("TOS_IMAGES", protocol);
    let files = env.root.join("pics");
    fs::create_dir_all(&files).unwrap();
    write(&files);
    env.tos(&["start"]);
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = env.attach(100, 30);
    s.wait_for(shown);
    (env, s)
}

#[test]
fn images_as_blocks_or_real() {
    // Blocks: the picture is drawn with half-block characters.
    let (_env, s) = finder_with_picture("e2e-blocks", "blocks");
    s.wait_for("▀");
    // kitty: blocks stand in while the picture is encoded, then the cells are left for the image.
    let (_env2, s2) = finder_with_picture("e2e-kitty", "kitty");
    s2.wait_until("the image placed instead of blocks", |t| !t.contains('▀'));
}

/// Plan: docs/plans/2026-12-28-svg-preview.md.
#[test]
fn svg_files_are_pictures() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../finder-core/tests/data");
    let copy = |folder: &Path| {
        fs::copy(data.join("shapes.svg"), folder.join("shapes.svg")).unwrap();
    };
    // Like finder-core's SVG tests, drawing needs rsvg-convert, or an ffmpeg built with librsvg.
    let ffmpeg = Command::new("ffmpeg").args(["-hide_banner", "-decoders"]).output();
    let draws = Command::new("rsvg-convert").arg("--version").output().is_ok()
        || ffmpeg.is_ok_and(|out| String::from_utf8_lossy(&out.stdout).contains("librsvg"));
    if !draws {
        // Without them the file's text shows, as it did before SVG files were drawn, and the header says why.
        eprintln!("skipped the picture: neither rsvg-convert nor an ffmpeg with librsvg is installed");
        let (_env, s) = finder_with_file("e2e-svg-text", "blocks", &copy, "svg · as text: drawing it needs");
        s.wait_for("<svg xmlns");
        return;
    }
    // The header has the size the file gives itself (its viewBox), and the picture is drawn in blocks, not as
    // the file's text.
    let (_env, s) = finder_with_file("e2e-svg", "blocks", &copy, "svg · 200×100");
    s.wait_for("▀");
    assert!(!s.text().contains("<svg"), "{}", s.text());
    // In a terminal with real images, the cells are left for the picture.
    let (_env2, s2) = finder_with_file("e2e-svg-kitty", "kitty", &copy, "svg · 200×100");
    s2.wait_until("the image placed instead of blocks", |t| !t.contains('▀'));
}

#[test]
fn pdf_text_pages_and_zoom() {
    // Like finder-core's PDF tests, this needs poppler-utils.
    if Command::new("pdftoppm").arg("-v").output().is_err() {
        eprintln!("skipped: poppler-utils isn't installed");
        return;
    }
    let env = Env::new("e2e-pdf");
    let files = env.root.join("pdfs");
    fs::create_dir_all(&files).unwrap();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../finder-core/tests/data");
    fs::copy(data.join("two-pages.pdf"), files.join("a.pdf")).unwrap();
    fs::copy(data.join("scanned.pdf"), files.join("b-scan.pdf")).unwrap();
    env.tos(&["start"]);
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = env.attach(100, 30);

    // Text first, with both pages and the page number and title in the header.
    let text = s.wait_for("Page one says alpha");
    s.wait_for("── page 2 ──");
    s.wait_for("page 1/2");
    assert!(text.contains("Fixture document"), "title in the header:\n{text}");

    // In the preview, t shows the page at fit width; this terminal gets it as blocks.
    s.send(b"l");
    s.send(b"t");
    s.wait_for("fit width");
    s.wait_until("the page drawn", |t| t.contains('▀') && !t.contains("rendering"));
    s.send(b"+");
    s.wait_for("150%");
    s.send(b"0");
    s.wait_for("fit width");
    s.send(b"]");
    s.wait_until("page 2 drawn", |t| t.contains("page 2/2") && !t.contains("rendering"));

    // t again: back to the text; h back to the list.
    s.send(b"t");
    s.wait_until("the text again", |t| t.contains("Page two says beta") && !t.contains('▀'));
    s.send(b"h");

    // A scanned PDF has no text, so it shows its page.
    s.send(b"j");
    s.wait_for("no text · showing images");
    s.wait_until("the scanned page drawn", |t| t.contains('▀'));
}

#[test]
fn pdf_page_view_with_kitty_images() {
    if Command::new("pdftoppm").arg("-v").output().is_err() {
        eprintln!("skipped: poppler-utils isn't installed");
        return;
    }
    let mut env = Env::new("e2e-pdf-kitty");
    env.set("TOS_IMAGES", "kitty");
    let files = env.root.join("pdfs");
    fs::create_dir_all(&files).unwrap();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../finder-core/tests/data");
    fs::copy(data.join("two-pages.pdf"), files.join("a.pdf")).unwrap();
    env.tos(&["start"]);
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = env.attach(100, 30);
    s.wait_for("Page one says alpha");
    s.send(b"lt");
    s.wait_until("the page placed as an image", |t| {
        t.contains("fit width") && !t.contains('▀') && !t.contains("rendering")
    });
    // Each scroll step is a new picture, placed in turn; on to page 2 at the end of page 1.
    s.send(b"jjjjj   ");
    s.wait_until("page 2 placed", |t| t.contains("page 2/2") && !t.contains('▀') && !t.contains("rendering"));
}

/// Opens a finder on `dir` in the test's session, which must be running.
fn open_finder(env: &Env, dir: &Path) {
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", dir.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

/// The program `o` runs to open a file in its default app.
const OPENER: &str = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };

/// Writes a stand-in for a program into `bin`: it writes its arguments and `DISPLAY` to `<bin>/<name>.out`.
fn fake_program(bin: &Path, name: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let out = bin.join(format!("{name}.out"));
    // Only shell built-ins, as the test's PATH may hold nothing else.
    let script =
        format!("#!/bin/sh\n{{ printf '%s\\n' \"$@\"; printf 'DISPLAY=%s\\n' \"$DISPLAY\"; }} > '{}'\n", out.display());
    let path = bin.join(name);
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    out
}

/// Writes a stand-in for `xdg-mime` into `bin`: every file is a `video/mp4`, whose default app is `default`
/// (none if it's empty).
fn fake_xdg_mime(bin: &Path, default: &str) {
    use std::os::unix::fs::PermissionsExt;
    let script = format!(
        "#!/bin/sh\ncase \"$2\" in\n  filetype) echo video/mp4 ;;\n  default) printf '%s' '{default}' ;;\nesac\n"
    );
    let path = bin.join("xdg-mime");
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// What a fake program wrote, once it has run.
fn ran(out: &Path) -> String {
    wait("the program to run", || fs::read_to_string(out).ok().filter(|t| t.contains("DISPLAY=")))
}

#[test]
fn video_preview_and_open() {
    // Like finder-core's video tests, this needs ffmpeg.
    if Command::new("ffprobe").arg("-version").output().is_err() {
        eprintln!("skipped: ffmpeg isn't installed");
        return;
    }
    let mut env = Env::new("e2e-video");
    let bin = env.root.join("bin");
    let files = env.root.join("clips");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(&files).unwrap();
    let opener = fake_program(&bin, OPENER);
    // A default app is set for videos, so o uses it (macOS has no xdg-mime; its open always has one).
    fake_xdg_mime(&bin, "org.gnome.Totem.desktop");
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../finder-core/tests/data");
    fs::copy(data.join("two-seconds.mp4"), files.join("clip.mp4")).unwrap();
    env.set("PATH", &format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default()));
    // The server starts with one display; the client that presses o has another.
    env.set("DISPLAY", ":41");
    env.tos(&["start"]);
    open_finder(&env, &files);
    env.set("DISPLAY", ":42");
    let s = env.attach(100, 30);

    // The header first, then the frame, drawn as blocks in this terminal.
    s.wait_for("video · 0:02 · 64×48 · h264");
    s.wait_until("the frame drawn", |t| t.contains('▀') && !t.contains("loading frame"));

    // Enter only focuses the preview; it plays and opens nothing.
    s.send(b"\r");
    sleep(Duration::from_millis(300));
    assert!(!opener.exists() && !s.text().contains("opening"), "{}", s.text());
    // o opens it in the default app, on the client's display.
    s.send(b"o");
    s.wait_for("opening clip.mp4 in its default app");
    let clip = files.join("clip.mp4");
    assert_eq!(ran(&opener), format!("{}\nDISPLAY=:42\n", clip.display()));
}

#[test]
fn spreadsheets_word_and_powerpoint() {
    let env = Env::new("e2e-office");
    let files = env.root.join("office");
    fs::create_dir_all(&files).unwrap();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../finder-core/tests/data");
    fs::copy(data.join("sheet.xlsx"), files.join("a-budget.xlsx")).unwrap();
    fs::copy(data.join("office.docx"), files.join("b-trip.docx")).unwrap();
    fs::copy(data.join("deck.pptx"), files.join("c-deck.pptx")).unwrap();
    env.tos(&["start"]);
    open_finder(&env, &files);
    let s = env.attach(140, 30);

    // The first sheet, with formulas' values and dates.
    s.wait_for("xlsx · sheet 1/2 Budget · 3 rows");
    s.wait_until("the table", |t| t.contains("Apples") && t.contains("2026-11-07") && t.contains("1.5"));
    // In the preview, ] shows the next sheet.
    s.send(b"l]");
    s.wait_for("sheet 2/2 Notes");
    s.wait_for("Second sheet");
    // Past the last sheet nothing happens, and no message takes the caption's place.
    s.send(b"]");
    sleep(Duration::from_millis(200));
    let bar = s.text().lines().last().unwrap_or_default().to_owned();
    // The status bar drops hints from the end when there isn't room, so only the first ones are checked.
    assert!(bar.contains("Enter grid · o app · [ ] sheet · / find"), "status bar: {bar}");

    // Enter opens that sheet in the grid; [ goes back a sheet there too.
    s.send(b"\r");
    s.wait_for("▦ a-budget.xlsx");
    s.wait_for("sheet 2/2 Notes · row 0/0 · col 1");
    s.send(b"[");
    s.wait_until("sheet 1 in the grid", |t| t.contains("sheet 1/2 Budget · row 0/2") && t.contains("Pears"));
    s.send(b"q");
    s.wait_until("grid closed", |t| !t.contains("▦ a-budget.xlsx"));

    // Word and PowerPoint as Markdown.
    s.send(b"hj");
    s.wait_until("the docx", |t| t.contains("Trip report") && t.contains("We went to Lisbon"));
    // The finder edits nothing: a docx preview's caption has no Enter, and Enter there says so.
    s.send(b"\r");
    s.wait_for("o app · [ ] page · / find · ←→ focus");
    assert!(!s.text().lines().last().unwrap_or_default().contains("Enter"), "{}", s.text());
    s.send(b"\r");
    s.wait_for("the finder doesn't edit files: o opens it in its default app");
    // ← back to the list, and on to the pptx.
    s.send(b"\x1b[Dj");
    s.wait_for("pptx · 3 slides");
    s.wait_for("2 · Results");
    s.wait_for("Mostly in Europe");
}

#[test]
fn video_without_ffmpeg_a_default_app_or_a_display() {
    let mut env = Env::new("e2e-video-none");
    let bin = env.root.join("bin");
    let files = env.root.join("clips");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("clip.mp4"), "not really a video").unwrap();
    // Nothing on PATH: no ffmpeg, no xdg-utils, no players.
    env.set("PATH", bin.to_str().unwrap());
    env.set("DISPLAY", ":42");
    env.tos(&["start"]);
    open_finder(&env, &files);
    let s = env.attach(100, 30);
    s.wait_for("video preview needs ffmpeg");
    s.send(b"o");
    if cfg!(target_os = "macos") {
        s.wait_for("o needs macOS's open command, which isn't on PATH");
    } else {
        // No xdg-utils, so no default app, and no player to fall back to.
        s.wait_for("no app for clip.mp4: set a default video player, or install mpv (package mpv)");
        // With no default app, ffplay plays it; and mpv, once there is one, before ffplay.
        fake_xdg_mime(&bin, "");
        let ffplay = fake_program(&bin, "ffplay");
        s.send(b"o");
        s.wait_for("playing clip.mp4 in ffplay (no default app for videos)");
        let clip = files.join("clip.mp4");
        assert_eq!(ran(&ffplay), format!("-autoexit\n-loglevel\nerror\n--\n{}\nDISPLAY=:42\n", clip.display()));
        let mpv = fake_program(&bin, "mpv");
        s.send(b"o");
        s.wait_for("playing clip.mp4 in mpv (no default app for videos)");
        assert_eq!(ran(&mpv), format!("--force-window=immediate\n--\n{}\nDISPLAY=:42\n", clip.display()));
    }

    // A client logged in over SSH, without X forwarding, has nowhere to show it.
    let opened = fake_program(&bin, OPENER);
    env.set("DISPLAY", "");
    env.set("WAYLAND_DISPLAY", "");
    env.set("SSH_CONNECTION", "10.0.0.2 50000 10.0.0.1 22");
    let ssh = env.attach(100, 30);
    ssh.wait_for("video preview needs ffmpeg");
    ssh.send(b"o");
    ssh.wait_for("no display to open it on: you're attached over SSH");
    sleep(Duration::from_millis(200));
    assert!(!opened.exists(), "the opener ran");
}

/// The finder's file list and preview are two real panes: borders drag, the preview goes fullscreen, closing
/// one closes both, and a narrow tab shows one at a time.
#[test]
fn finder_is_two_panes() {
    let env = Env::new("e2e-twopane");
    let files = env.root.join("files");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("a.txt"), "first file\n").unwrap();
    env.tos(&["start"]);
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = env.attach(100, 30);
    s.wait_for("first file");
    let pane = |kind: &str| env.panes().into_iter().find(|p| p["kind"] == kind).unwrap();
    let (list, preview) = (pane("finder"), pane("preview"));
    assert_eq!((list["pane_columns"].as_u64(), preview["pane_columns"].as_u64()), (Some(35), Some(65)));
    assert_eq!(list["is_focused"], true);

    // Drag the border (where the two frames meet, columns 34 and 35) to column 50.
    s.send(b"\x1b[<0;36;11M\x1b[<32;45;11M\x1b[<32;51;11M\x1b[<0;51;11m");
    wait("the list wider", || (pane("finder")["pane_columns"].as_u64() > Some(45)).then_some(()));

    // l focuses the preview pane; Ctrl+p f makes it fullscreen, and h comes back to the list.
    s.send(b"l");
    wait("preview focused", || (pane("preview")["is_focused"] == true).then_some(()));
    s.send(b"\x10f");
    wait("preview fullscreen", || (pane("preview")["is_fullscreen"] == true).then_some(()));
    assert_eq!(pane("finder")["visible"], false);
    s.send(b"h");
    wait("back to the list", || {
        let list = pane("finder");
        (list["is_focused"] == true && list["visible"] == true).then_some(())
    });

    // Closing the preview closes the finder too.
    let id = pane("preview")["id"].as_u64().unwrap();
    env.tos(&["action", "close-pane", "-p", &format!("preview_{id}")]);
    wait("both gone", || env.panes().iter().all(|p| p["kind"] == "terminal").then_some(()));
    drop(s);

    // In a narrow terminal a finder tab shows its focused pane; l and h switch.
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = env.attach(50, 24);
    s.wait_for("a.txt");
    wait("only the list", || (pane("preview")["visible"] == false && pane("finder")["visible"] == true).then_some(()));
    s.send(b"l");
    s.wait_for("first file");
    wait("only the preview", || (pane("finder")["visible"] == false).then_some(()));
}

/// A session saved when the finder was one pane comes back with the finder as two.
#[test]
fn old_one_pane_finder_comes_back_as_two() {
    let env = Env::new("e2e-oldfinder");
    let files = env.root.join("files");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("a.txt"), "a").unwrap();
    fs::write(files.join("b.txt"), "the second file\n").unwrap();
    let dir = files.to_str().unwrap();
    let saved = serde_json::json!({
        "version": 1, "frames": true, "active": 0,
        "tabs": [{
            "name": "finder", "auto_name": false, "zoomed": false, "sync": false, "focus": 0,
            "layout": {"Pane": {
                "kind": "Finder", "name": null, "cwd": dir, "command": null,
                // `editing` named the file open in the finder's editor, which went on 2026-12-27: it's ignored.
                "finder": {"dir": dir, "selected": "b.txt", "show_hidden": false, "focus_preview": true,
                           "scroll": 0, "editing": files.join("a.txt")}
            }}
        }]
    });
    let sessions = env.root.join("state/sessions");
    fs::create_dir_all(&sessions).unwrap();
    fs::write(sessions.join(format!("{}.json", env.session)), saved.to_string()).unwrap();

    let s = env.attach(100, 30);
    s.wait_for("the second file");
    let kinds: Vec<_> = env.panes().iter().map(|p| p["kind"].as_str().unwrap().to_owned()).collect();
    assert_eq!(kinds, ["finder", "preview"]);
}

/// The grid is a table to copy cells from. It edited CSV until 2026-12-27; now no key changes the file.
#[test]
fn csv_grid_copies_and_never_edits() {
    let env = Env::new("e2e-grid");
    let files = env.root.join("sheet");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("data.csv"), "name,qty\napple,3\npear,10\n").unwrap();
    env.tos(&["start"]);
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", files.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let s = env.attach(100, 30);
    s.wait_for("data.csv");
    // Enter focuses the preview; Enter there opens the grid.
    s.send(b"\r\r");
    s.wait_for("▦ data.csv");
    s.wait_for("row 0/2");
    // v starts a range at apple; down and right stretch it to pear's qty; y copies it as tab-separated text.
    s.send(b"jvjl");
    // At 100 columns only the caption's first hint fits beside the key list.
    s.wait_until("the range's caption", |t| t.lines().last().is_some_and(|l| l.ends_with(" y copy")));
    s.send(b"y");
    let clip = wait("clipboard", || s.proxy.clipboard.lock().unwrap().last().cloned());
    assert_eq!(clip, "apple\t3\npear\t10");
    s.wait_for("copied 2 rows × 2 columns");
    // Back to the top left, then the keys that changed apple's qty from 3 to 5 and added a row under it: `j` and
    // `l` move to the 3, and nothing changes, on screen or in the file.
    s.send(b"g0");
    s.send(b"jle\x7f5\ra");
    let text = s.wait_for("row 1/2 · col 2");
    assert!(!text.contains("unsaved") && text.contains("apple") && text.contains("pear"), "{text}");
    assert_eq!(fs::read_to_string(files.join("data.csv")).unwrap(), "name,qty\napple,3\npear,10\n");
    // Ctrl+e closes.
    s.send(b"\x05");
    s.wait_until("grid closed", |t| !t.contains("▦ data.csv"));
}

/// ← and → move focus (and up and into folders), ↓ ↑ move and scroll, [ ] page, and the captions say so in the
/// room a 130-column status bar leaves.
#[test]
fn finder_arrows_pages_and_captions() {
    let env = Env::new("e2e-arrows");
    let files = env.root.join("files");
    fs::create_dir_all(files.join("sub")).unwrap();
    fs::write(files.join("sub/inner.txt"), "inside the folder\n").unwrap();
    let long: String = (1..=300).map(|i| format!("line {i}\n")).collect();
    fs::write(files.join("a-long.txt"), long).unwrap();
    fs::write(files.join("b-page.html"), "<h1>Hello page</h1><p>Some words.</p>").unwrap();
    env.tos(&["start"]);
    open_finder(&env, &files);
    let s = env.attach(130, 30);
    let bar = |s: &Screen| s.text().lines().last().unwrap_or_default().to_owned();
    let shows = |t: &str, line: &str| t.lines().any(|l| unframe(l).ends_with(line));

    // sub/ comes first. → goes into it, ← comes back up.
    s.wait_for("inner.txt");
    s.send(b"\x1b[C");
    s.wait_until("inside sub/", |t| t.contains("files/sub") && t.contains("inside the folder"));
    s.send(b"\x1b[D");
    s.wait_until("back up", |t| t.contains("a-long.txt"));

    // ↓ to the long file; → focuses its preview, where ↓ scrolls and ] and [ page.
    s.send(b"\x1b[B");
    s.wait_until("the long file", |t| shows(t, "line 1"));
    s.send(b"\x1b[C");
    s.wait_until("the preview's caption", |_| bar(&s).ends_with("o app · [ ] page · / find · ←→ focus"));
    s.send(b"\x1b[B\x1b[B\x1b[B");
    s.wait_until("scrolled 3 lines", |t| shows(t, "line 4") && !shows(t, "line 3"));
    s.send(b"]");
    s.wait_until("a page down", |t| !shows(t, "line 4") && shows(t, "line 40"));
    s.send(b"[");
    s.wait_until("a page up", |t| shows(t, "line 4") && !shows(t, "line 3"));
    // ↑ scrolls back; ← returns to the list.
    s.send(b"\x1b[A");
    s.wait_until("scrolled up", |t| shows(t, "line 3"));
    s.send(b"\x1b[D");

    // At 130 columns the list's caption keeps its first hints, Enter-less.
    s.send(b"\x1b[B");
    s.wait_for("Hello page");
    s.wait_until("the list's caption", |_| bar(&s).ends_with("o app · ←→ focus · / filter"));
}

/// Prints what a split session and the finder look like. Run with:
/// `cargo test -p tos --test e2e show_screens -- --ignored --nocapture`
#[test]
#[ignore]
fn show_screens() {
    let env = Env::new("e2e-show");
    let s = env.attach(110, 28);
    s.wait_for("$");
    s.send(b"echo left pane\r");
    s.send(b"\x10r");
    s.send(b"echo right pane\r");
    s.send(b"\x10d");
    s.wait_for("right pane");
    sleep(Duration::from_millis(300));
    println!("{}\n{}", "=".repeat(110), s.text());
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/plans").canonicalize().unwrap();
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", docs.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success());
    s.send(b"j");
    sleep(Duration::from_millis(500));
    println!("{}\n{}", "=".repeat(110), s.text());
    // The CSV grid.
    let sheet = env.root.join("sheet");
    fs::create_dir_all(&sheet).unwrap();
    fs::write(
        sheet.join("fruit.csv"),
        "name,qty,colour,notes\napple,3,red,crisp\npear,10,green,\"soft, sweet\"\nkiwi,7,brown,\n",
    )
    .unwrap();
    let out = Command::new(TOS)
        .args(["-s", &env.session, "finder", sheet.to_str().unwrap()])
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .output()
        .unwrap();
    assert!(out.status.success());
    s.wait_for("fruit.csv");
    s.send(b"\r\rjl");
    sleep(Duration::from_millis(300));
    println!("{}\n{}", "=".repeat(110), s.text());
}

/// Opens a file in the real Neovim with `tos edit` (needs `nvim`), types, and closes without saving. Run with:
/// `cargo test -p tos --test e2e real_neovim -- --ignored --nocapture`
#[test]
#[ignore]
fn real_neovim() {
    let mut env = Env::new("e2e-nvim");
    env.vars.retain(|(k, _)| k != "TOS_EDITOR");
    let files = env.root.join("n");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("a.md"), "# Hello\n").unwrap();
    let s = env.attach(110, 26);
    s.wait_for("$");
    env.tos(&["edit", files.join("a.md").to_str().unwrap()]);
    s.wait_for("Ctrl+s save");
    // Ctrl+s saves: tos hands it to Neovim instead of starting scroll mode.
    s.send(b"saved line\x13");
    wait("Ctrl+s saved the file", || {
        fs::read_to_string(files.join("a.md")).unwrap().contains("saved line").then_some(())
    });
    s.send(b" more");
    s.wait_for("saved line more");
    println!("{}", s.text());
    // Ctrl+e asks to save the rest; answer No.
    s.send(b"\x05");
    s.wait_for("Save changes");
    s.send(b"n");
    s.wait_until("nvim closed", |t| !t.contains("Ctrl+s save"));
    assert_eq!(fs::read_to_string(files.join("a.md")).unwrap(), "saved line# Hello\n");
    println!("{}", s.text());
}

/// An Env without Neovim: `PATH` is `bin` (made empty, for stand-ins), and `HOME` has no `~/.local/bin/nvim`.
fn env_without_neovim(session: &str) -> (Env, PathBuf) {
    let mut env = Env::new(session);
    let bin = env.root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    env.set("PATH", &bin.display().to_string());
    let home = env.root.display().to_string();
    env.set("HOME", &home);
    (env, bin)
}

/// A stand-in editor at `path`: says which file it got and waits for a line.
fn stand_in_editor(path: &Path) {
    fs::write(path, "#!/bin/sh\necho \"EDITING $1\"\nread line\n").unwrap();
    Command::new("chmod").arg("755").arg(path).status().unwrap();
}

/// Opens `a.md` with `tos edit` in `env` and waits for the stand-in editor. (Until 2026-12-27 these tests
/// opened it from the finder, which no longer edits.)
fn edit_a_file(env: &Env) -> Screen {
    let files = env.root.join("f");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("a.md"), "# Hi\n").unwrap();
    env.tos(&["start"]);
    let s = env.attach(130, 30);
    env.tos(&["edit", files.join("a.md").to_str().unwrap()]);
    s.wait_for("EDITING");
    s
}

/// Without Neovim, `tos edit` opens nano, and a tip says once how to get Neovim.
/// Plan: docs/plans/2026-11-13-editor-save-keys.md ("nano before the default editor").
#[test]
fn editing_without_neovim_opens_nano() {
    let (mut env, bin) = env_without_neovim("e2e-nano");
    stand_in_editor(&bin.join("nano"));
    // The default editor comes after nano.
    let other = env.root.join("ed");
    stand_in_editor(&other);
    env.set("VISUAL", &other.display().to_string());
    let s = edit_a_file(&env);
    s.wait_for("editing in nano: Neovim isn't installed");
    s.send(b"\r");
    s.wait_until("the editor closed", |t| !t.contains("EDITING"));
}

/// Without Neovim or nano, `tos edit` opens `$VISUAL` (or `$EDITOR`, or vi).
#[test]
fn editing_without_neovim_or_nano_opens_visual() {
    let (mut env, _bin) = env_without_neovim("e2e-nonano");
    let editor = env.root.join("ed");
    stand_in_editor(&editor);
    env.set("VISUAL", &editor.display().to_string());
    let s = edit_a_file(&env);
    s.wait_for("editing in ed: Neovim isn't installed");
    s.send(b"\r");
    s.wait_until("the editor closed", |t| !t.contains("EDITING"));
}

/// Without Neovim, `tos edit` opens a file in the real nano (needs `/usr/bin/nano`, and no `nvim` there): Ctrl+s, handed to
/// nano by tos, saves, and Ctrl+x closes. Run with:
/// `cargo test -p tos --test e2e real_nano -- --ignored --nocapture`
#[test]
#[ignore]
fn real_nano() {
    let (mut env, _bin) = env_without_neovim("e2e-realnano");
    env.set("PATH", "/usr/bin:/bin");
    env.set("TERM", "xterm-256color");
    let files = env.root.join("n");
    fs::create_dir_all(&files).unwrap();
    fs::write(files.join("a.txt"), "hello\n").unwrap();
    env.tos(&["start"]);
    let s = env.attach(110, 26);
    env.tos(&["edit", files.join("a.txt").to_str().unwrap()]);
    s.wait_for("GNU nano");
    s.send(b"more ");
    s.wait_for("more hello");
    s.send(b"\x13");
    wait("Ctrl+s saved the file", || {
        (fs::read_to_string(files.join("a.txt")).unwrap() == "more hello\n").then_some(())
    });
    println!("{}", s.text());
    s.send(b"\x18");
    s.wait_until("nano closed", |t| !t.contains("GNU nano"));
}

/// The target name the installer picks on this machine.
fn release_target() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        other => panic!("no release target for {other:?}"),
    }
}

/// A release folder like GitHub's: install.sh, and a tarball whose `tos` is a script printing `version`.
fn fake_release(dir: &Path, version: &str) {
    let target = release_target();
    let folder = format!("tos-{version}-{target}");
    fs::create_dir_all(dir.join(&folder)).unwrap();
    let bin = dir.join(&folder).join("tos");
    fs::write(&bin, format!("#!/bin/sh\necho 'tos {version} (extension API 2)'\n")).unwrap();
    Command::new("chmod").arg("755").arg(&bin).status().unwrap();
    let tarball = format!("tos-{target}.tar.gz");
    let script = format!(
        "tar -czf {tarball} {folder} && (sha256sum {tarball} 2>/dev/null || shasum -a 256 {tarball}) > {tarball}.sha256"
    );
    assert!(Command::new("sh").arg("-c").arg(script).current_dir(dir).status().unwrap().success());
    fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/install.sh"), dir.join("install.sh")).unwrap();
}

/// Stands in for GitHub: `/releases/latest` redirects to the tag of `version`. Returns the releases URL.
fn fake_github(version: &str) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let location = format!("http://127.0.0.1:{port}/releases/tag/v{version}");
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 1024];
            let _ = std::io::Read::read(&mut stream, &mut buf);
            let reply =
                format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            let _ = std::io::Write::write_all(&mut stream, reply.as_bytes());
        }
    });
    format!("http://127.0.0.1:{port}/releases")
}

/// Lays this build out as the installer would: `<data>/termos/versions/<version>/tos`, `<root>/bin/tos` a symlink
/// to it, and `install-dir` noting `<root>/bin`. Returns `<root>/bin/tos`.
fn install_like_the_installer(env: &Env) -> PathBuf {
    let data = env.root.join("data/termos");
    let installed = data.join("versions").join(env!("CARGO_PKG_VERSION"));
    fs::create_dir_all(&installed).unwrap();
    copy_program(TOS, installed.join("tos"));
    let bin = env.root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(installed.join("tos"), bin.join("tos")).unwrap();
    fs::write(data.join("install-dir"), format!("{}\n", bin.display())).unwrap();
    bin.join("tos")
}

/// Runs `<exe> update <args>` with the test's variables, a throwaway HOME and no PATH changes.
fn run_update(env: &Env, exe: &Path, args: &[&str], extra: &[(&str, String)]) -> std::process::Output {
    Command::new(exe)
        .arg("update")
        .args(args)
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("HOME", env.root.join("home"))
        .env("TOS_NO_MODIFY_PATH", "1")
        .envs(extra.iter().map(|(k, v)| (k, v)))
        .output()
        .unwrap()
}

#[test]
fn update_replaces_an_installed_tos_and_keeps_the_one_before() {
    let env = Env::new("e2e-update");
    let tos = install_like_the_installer(&env);
    let versions = env.root.join("data/termos/versions");
    let release = env.root.join("release");
    fake_release(&release, "9.9.9");
    let from_release = [("TOS_DOWNLOAD_URL", format!("file://{}", release.display()))];

    // A tos that the installer didn't put there (this test's own build) isn't replaced.
    let out = run_update(&env, Path::new(TOS), &[], &from_release);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("wasn't installed by the installer"), "{out:?}");

    // The installed one is: bin/tos now points at 9.9.9, and the version before stays for running sessions.
    // A session started before the update is told how to move to 9.9.9, by tos rather than by the installer.
    env.tos(&["start"]);
    let out = run_update(&env, &tos, &[], &from_release);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(fs::read_link(&tos).unwrap(), versions.join("9.9.9/tos"));
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.contains("running sessions still use the old version: e2e-update."), "{said}");
    assert!(said.contains("To move them to 9.9.9: run `tos restart e2e-update`."), "{said}");
    assert!(!said.contains("tos install: tos sessions from before"), "{said}");
    assert!(versions.join(env!("CARGO_PKG_VERSION")).join("tos").exists());
    let said = Command::new(&tos).arg("--version").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&said.stdout).trim(), "tos 9.9.9 (extension API 2)");
}

#[test]
fn update_does_nothing_when_already_the_newest() {
    if Command::new("curl").arg("--version").output().is_err() {
        eprintln!("curl isn't installed; skipping");
        return;
    }
    let env = Env::new("e2e-update-newest");
    let tos = install_like_the_installer(&env);
    let before = fs::read_link(&tos).unwrap();
    let github = fake_github(env!("CARGO_PKG_VERSION"));
    let out = run_update(&env, &tos, &[], &[("TOS_RELEASES_URL", github)]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.contains(&format!("tos {} is already the newest release", env!("CARGO_PKG_VERSION"))), "{said}");
    assert_eq!(fs::read_link(&tos).unwrap(), before);
}

#[test]
fn update_to_a_release_without_update_needs_force() {
    let env = Env::new("e2e-update-old");
    let tos = install_like_the_installer(&env);
    let release = env.root.join("release");
    fake_release(&release, "0.2.0");
    let from_release = [("TOS_DOWNLOAD_URL", format!("file://{}", release.display()))];

    let out = run_update(&env, &tos, &["--version", "0.2.0"], &from_release);
    assert!(!out.status.success());
    let why = String::from_utf8_lossy(&out.stderr);
    assert!(why.contains("doesn't have `tos update`") && why.contains("--force"), "{why}");
    assert_eq!(fs::read_link(&tos).unwrap().parent().unwrap().file_name().unwrap(), env!("CARGO_PKG_VERSION"));

    let out = run_update(&env, &tos, &["--version", "0.2.0", "--force"], &from_release);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(fs::read_link(&tos).unwrap(), env.root.join("data/termos/versions/0.2.0/tos"));

    // Before the rename it was tb, which `tos update` can't install even with --force.
    let out = run_update(&env, Path::new(TOS), &["--version", "0.1.1", "--force"], &from_release);
    assert!(String::from_utf8_lossy(&out.stderr).contains("called tb"), "{out:?}");
}

#[test]
fn update_notice_shows_a_newer_release() {
    if Command::new("curl").arg("--version").output().is_err() {
        eprintln!("curl isn't installed; skipping");
        return;
    }
    let mut env = Env::new("e2e-notice");
    env.vars.retain(|(k, _)| k != "TOS_NO_UPDATE_CHECK");
    env.set("TOS_RELEASES_URL", &fake_github("9.9.9"));
    let s = env.attach(120, 20);
    s.wait_for("tos 9.9.9 is available: run tos update");
    // The answer is kept for a day, so other sessions don't ask again.
    let kept = fs::read_to_string(env.root.join("state/update-check")).unwrap();
    assert!(kept.trim().ends_with(" 9.9.9"), "{kept}");
}

/// Runs `tos hook --agent AGENT` as an agent in pane `pane` would, with `payload` on stdin.
fn run_hook(env: &Env, pane: u64, agent: &str, payload: &serde_json::Value) -> String {
    use std::io::Write;
    let mut child = Command::new(TOS)
        .args(["hook", "--agent", agent])
        // Only a test that sets it has it, even when the tests themselves run under Claude Code.
        .env_remove("CLAUDE_PROJECT_DIR")
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("TOS_SESSION", &env.session)
        .env("TOS_PANE_ID", pane.to_string())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(payload.to_string().as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "tos hook failed");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Plan: docs/plans/2026-11-17-agent-plan-pane.md.
#[test]
fn docs_pane_shows_the_markdown_an_agent_writes() {
    let env = Env::new("e2e-docs");
    let work = env.root.join("work");
    fs::create_dir_all(work.join("docs")).unwrap();
    fs::write(work.join("docs/plan.md"), "# The export plan\n\nStep one: add the button.\n").unwrap();
    fs::write(work.join("main.rs"), "fn main() {}\n").unwrap();
    fs::write(work.join("README.md"), "# Read me\n").unwrap();
    fs::write(env.root.join("outside.md"), "# Outside\n").unwrap();
    let s = env.attach(120, 30);
    s.wait_for("$");
    let agent = env.focused();
    let write = |file: &Path| serde_json::json!({"cwd": work, "tool_name": "Write", "tool_input": {"file_path": file}});

    // Not Markdown, and outside the agent's folder: nothing opens. Claude's hook prints nothing.
    assert_eq!(run_hook(&env, agent, "claude", &write(&work.join("main.rs"))), "");
    run_hook(&env, agent, "claude", &write(&env.root.join("outside.md")));
    sleep(Duration::from_millis(300));
    assert!(env.panes().iter().all(|p| p["kind"] != "docs"), "nothing should show yet");

    // A plan in its folder: the docs pane opens on the tab's right edge, full height, and the focus stays.
    run_hook(&env, agent, "claude", &write(&work.join("docs/plan.md")));
    let docs = wait("the docs pane", || env.panes().into_iter().find(|p| p["kind"] == "docs"));
    let agent_pane = env.panes().into_iter().find(|p| p["id"] == agent).unwrap();
    assert!(docs["x"].as_u64() > agent_pane["x"].as_u64(), "docs pane on the right: {docs}");
    assert_eq!(docs["y"], agent_pane["y"]);
    assert_eq!(env.focused(), agent, "the focus stays on the agent");
    s.wait_for("docs/plan.md");
    s.wait_for("Step one: add the button.");
    // Following shows the plan alone, filtered for it (docs/plans/2026-11-27-docs-pane-follow-filter.md), filling
    // the pane (docs/plans/2026-12-12-docs-pane-open-file-fills.md); the folder's other Markdown files are listed
    // too, and Esc goes back to the list of them.
    let text = s.wait_for("/plan.md · 1 of 2 · following · Esc lists");
    assert!(!text.contains("README.md"), "{text}");
    env.tos(&["action", "focus-pane-id", &docs["id"].to_string()]);
    s.send(b"\x1b");
    s.wait_until("the other files", |t| t.contains("▸ README.md") && t.contains("docs · 2 · following"));
    env.tos(&["action", "focus-pane-id", &agent.to_string()]);

    // A second file goes on top and opens, alone again: the plan's header goes.
    fs::write(work.join("notes.md"), "# Notes\n\nSecond file.\n").unwrap();
    let agy = serde_json::json!({"cwd": work, "toolCall": {"name": "write_to_file", "args": {"TargetFile": work.join("notes.md")}}});
    assert_eq!(run_hook(&env, agent, "agy", &agy).trim(), "{}", "agy expects {{}}");
    s.wait_for("Second file.");
    let text = s.wait_until("plan.md to go", |t| !t.contains("Step one") && t.contains("/notes.md · 1 of 3"));
    assert!(!text.contains("docs/plan.md"), "{text}");

    // Closed by the user, it stays closed: new files count up in the status bar, and toggle-docs reopens it.
    env.tos(&["action", "close-pane", "-p", &docs["id"].to_string()]);
    wait("the docs pane to close", || env.panes().iter().all(|p| p["kind"] != "docs").then_some(()));
    fs::write(work.join("later.md"), "# Later\n").unwrap();
    run_hook(&env, agent, "claude", &write(&work.join("later.md")));
    s.wait_for("▤ docs: 1 new");
    assert!(env.panes().iter().all(|p| p["kind"] != "docs"));
    env.tos(&["action", "toggle-docs"]);
    wait("the docs pane again", || env.panes().into_iter().find(|p| p["kind"] == "docs"));
    s.wait_for("later.md");
    s.wait_until("the status segment to go", |t| !t.contains("▤ docs"));

    // Ctrl+t d hides it and brings it back, with the same list.
    s.send(b"\x14");
    s.send(b"d");
    wait("Ctrl+t d to hide it", || env.panes().iter().all(|p| p["kind"] != "docs").then_some(()));
    s.send(b"\x14");
    s.send(b"d");
    wait("Ctrl+t d to bring it back", || env.panes().into_iter().find(|p| p["kind"] == "docs"));
    s.wait_for("later.md");
    assert_eq!(env.focused(), agent, "the focus stays on the agent");
}

/// A shell command's Markdown shows too: the files its text names that changed while it ran, looked for in the
/// folder the agent started in as well as its shell's. Plan: docs/plans/2026-12-23-docs-pane-shell-writes.md.
#[test]
fn docs_pane_shows_the_markdown_a_shell_command_writes() {
    let mut env = Env::new("e2e-docs-shell");
    let work = env.root.join("work");
    fs::create_dir_all(work.join("sub")).unwrap();
    fs::write(work.join("README.md"), "# Read me\n").unwrap();
    let made = Instant::now();
    // Claude Code gives its hooks the folder it started in; the payload's `cwd` is its shell's folder.
    env.set("CLAUDE_PROJECT_DIR", &work.to_string_lossy());
    let s = env.attach(120, 30);
    s.wait_for("$");
    let agent = env.focused();
    let bash = |cwd: &Path, command: &str| serde_json::json!({"cwd": cwd, "tool_name": "Bash", "tool_input": {"command": command}, "duration_ms": 20});

    // A command that only reads a file, one written before the command began (with the 2 seconds the hook
    // allows to spare): nothing opens.
    sleep(Duration::from_millis(2300).saturating_sub(made.elapsed()));
    assert_eq!(run_hook(&env, agent, "claude", &bash(&work, "grep -n Read README.md; cat missing.md")), "");
    sleep(Duration::from_millis(300));
    assert!(env.panes().iter().all(|p| p["kind"] != "docs"), "nothing should show yet");

    // The shell has moved to work/sub, and a subshell writes into the folder the agent started in. The file is
    // found there, and the docs pane starts there: it lists README.md too, which the command only mentions.
    fs::write(work.join("notes.md"), "# Notes\n\nFrom the shell. See `README.md`.\n").unwrap();
    let command = "(cd .. && cat > notes.md <<'E'\n# Notes\n\nFrom the shell. See `README.md`.\nE\n)";
    run_hook(&env, agent, "claude", &bash(&work.join("sub"), command));
    wait("the docs pane", || env.panes().into_iter().find(|p| p["kind"] == "docs"));
    s.wait_for("From the shell.");
    s.wait_for("/notes.md · 1 of 2 · following");
    assert_eq!(env.focused(), agent, "the focus stays on the agent");

    // A file that Write names by its full path shows, though it's outside the shell's folder.
    fs::write(work.join("top.md"), "# Top\n\nWritten with the tool.\n").unwrap();
    let write = serde_json::json!({"cwd": work.join("sub"), "tool_name": "Write",
        "tool_input": {"file_path": work.join("top.md")}, "duration_ms": 20});
    run_hook(&env, agent, "claude", &write);
    s.wait_for("Written with the tool.");
    s.wait_for("/top.md · 1 of 3 · following");

    // One command creates a file and then edits an older one: following ends on the new file, and stays there.
    fs::write(work.join("new.md"), "# New\n\nCreated by the shell.\n").unwrap();
    sleep(Duration::from_millis(60));
    fs::write(work.join("README.md"), "# Read me\n\nSee new.md.\n").unwrap();
    let command = "cat > new.md <<'E'\n# New\n\nCreated by the shell.\nE\necho 'See new.md.' >> README.md";
    run_hook(&env, agent, "claude", &bash(&work, command));
    s.wait_for("/new.md · 1 of 4 · following");
    sleep(Duration::from_millis(400));
    let text = s.wait_for("Created by the shell.");
    assert!(text.contains("/new.md · 1 of 4 · following"), "{text}");
}

/// Ctrl+t d with no agent: the docs pane lists the Markdown files of the focused pane's repository, from its top
/// folder, and leaves out what .gitignore ignores. Plan: docs/plans/2026-11-17-agent-plan-pane.md.
#[test]
fn docs_pane_lists_the_repository() {
    let env = Env::new("e2e-docsrepo");
    let repo = env.root.join("repo");
    for (f, text) in [
        ("README.md", "# The repository\n"),
        ("docs/guide.md", "# Guide\n\nHow to use it.\n"),
        ("crates/app/src/main.rs", "fn main() {}\n"),
        ("target/build.md", "# Built\n"),
        (".gitignore", "target/\n"),
    ] {
        fs::create_dir_all(repo.join(f).parent().unwrap()).unwrap();
        fs::write(repo.join(f), text).unwrap();
    }
    assert!(Command::new("git").arg("-C").arg(&repo).args(["init", "-q"]).status().unwrap().success());
    let s = env.attach(120, 30);
    s.wait_for("$");
    let shell = env.focused();
    s.send(format!("cd {}\r", repo.join("crates/app").display()).as_bytes());
    sleep(Duration::from_millis(300));
    s.send(b"\x14");
    s.send(b"d");
    let docs = wait("the docs pane", || env.panes().into_iter().find(|p| p["kind"] == "docs"));
    assert_eq!(env.focused(), shell, "the focus stays");
    let text = s.wait_until("the repository's files", |t| t.contains("README.md") && t.contains("docs/guide.md"));
    assert!(!text.contains("build.md"), "ignored files stay out: {text}");
    assert!(docs["cwd"].as_str().is_some_and(|c| c.ends_with("crates/app")), "{docs}");

    // `/` filters the list (docs/plans/2026-11-23-docs-pane-filter.md): only the guide shows, and Enter opens it.
    env.tos(&["action", "focus-pane-id", &docs["id"].to_string()]);
    s.send(b"/gui");
    let text = s.wait_until("the filter", |t| t.contains("/gui▏ · 1 of 2"));
    assert!(!text.contains("README.md"), "{text}");
    s.send(b"\r");
    s.wait_until("the guide, open", |t| t.contains("How to use it.") && t.contains("/gui · 1 of 2 · Esc lists"));
    // Esc goes back to the matches (docs/plans/2026-12-12-docs-pane-open-file-fills.md); Esc again clears the filter,
    // and Enter opens the guide, still highlighted.
    s.send(b"\x1b");
    s.wait_until("the matches", |t| t.contains("▸ docs/guide.md") && t.contains("/gui · 1 of 2 · Esc clears"));
    s.send(b"\x1b");
    s.wait_until("the list, whole again", |t| t.contains("README.md") && t.contains("docs · 2 · f follows"));
    s.send(b"\r");
    s.wait_until("the guide, open again", |t| t.contains("How to use it.") && t.contains("Esc lists"));

    // docs/plans/2026-12-12-find-in-preview-and-docs.md: with the guide open, `/` finds in it as you type, and
    // Enter keeps what it found.
    s.send(b"/use it");
    s.wait_until("a match in the guide", |t| t.contains("/use it▏ · match 1 of 1"));
    s.send(b"\r");
    s.wait_until("kept", |t| t.contains("/use it · match 1 of 1 · n next"));
    // Esc clears it, and Esc again lists the files, where `/` finds files: "repository" is only in README.md's
    // title (docs/plans/2026-12-12-docs-pane-back-and-search.md).
    s.send(b"\x1b");
    s.wait_until("cleared", |t| t.contains("How to use it.") && t.contains("docs · 2 · f follows · Esc lists"));
    s.send(b"\x1b");
    s.wait_until("the list", |t| t.contains("▸ docs/guide.md"));
    s.send(b"/repository");
    s.wait_until("a match by title", |t| t.contains("/repository▏ · 1 of 2") && t.contains("The repository"));
    s.send(b"\r");
    s.wait_until("README.md, open", |t| t.contains("/repository · 1 of 2 · Esc lists"));
    // Backspace goes back: the list with no filter, then the guide.
    s.send(b"\x7f");
    s.wait_until("the list again", |t| t.contains("▸ docs/guide.md") && t.contains("docs · 2 · f follows"));
    s.send(b"\x7f");
    s.wait_until("the guide again", |t| t.contains("How to use it.") && t.contains("docs · 2 · f follows · Esc lists"));
}

/// The docs pane's list is by folder, then last modified, and a file modified on disk moves up in its folder.
/// Plan: docs/plans/2026-12-29-docs-pane-sorted-by-folder.md.
#[test]
fn docs_pane_sorts_by_folder_then_modified() {
    let env = Env::new("e2e-docssort");
    let work = env.root.join("work");
    let hours_ago = |f: &str, h: u64| {
        let path = work.join(f);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "# Text\n").unwrap();
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(std::time::SystemTime::now() - Duration::from_secs(h * 3600)).unwrap();
    };
    hours_ago("README.md", 1);
    hours_ago("docs/plans/a.md", 5);
    hours_ago("docs/cli/c.md", 4);
    hours_ago("docs/plans/b.md", 3);
    let s = env.attach(120, 30);
    s.wait_for("$");
    s.send(format!("cd {}\r", work.display()).as_bytes());
    sleep(Duration::from_millis(300));
    s.send(b"\x14");
    s.send(b"d");
    let in_order = |t: &str, files: [&str; 4]| {
        let at: Vec<_> = files.iter().map(|f| t.find(&format!("▸ {f}"))).collect();
        at.iter().all(Option::is_some) && at.is_sorted()
    };
    s.wait_until("by folder, then modified", |t| {
        in_order(t, ["docs/cli/c.md", "docs/plans/b.md", "docs/plans/a.md", "README.md"])
    });
    hours_ago("docs/plans/a.md", 0);
    // On macOS the files' folders aren't watched: the next listing notices the change, up to 20 seconds later.
    let timeout = if cfg!(target_os = "macos") { Duration::from_secs(40) } else { TIMEOUT };
    s.wait_within(timeout, "a.md above b.md", |t| {
        in_order(t, ["docs/cli/c.md", "docs/plans/a.md", "docs/plans/b.md", "README.md"])
    });
}

#[test]
fn agent_launchers_add_their_hook() {
    let env = Env::new("e2e-launch");
    let bin = env.root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let args_out = env.root.join("args.txt");
    // A stand-in for Claude Code that records its arguments, each ending in a NUL: the prompt has lines.
    let fake = format!("#!/bin/sh\nprintf '%s\\0' \"$@\" > '{}'\n", args_out.display());
    fs::write(bin.join("claude"), fake).unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(bin.join("claude"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:/usr/bin:/bin", bin.display());
    let config = env.root.join("config");
    let launch = |args: &[&str]| {
        Command::new(TOS)
            .args(args)
            .envs(env.vars.iter().map(|(k, v)| (k, v)))
            .env("PATH", &path)
            .env("XDG_CONFIG_HOME", &config)
            .output()
            .unwrap()
    };

    let out = launch(&["claude", "--resume", "--help"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let read_args = || -> Vec<String> {
        let text = fs::read_to_string(&args_out).unwrap();
        text.split_terminator('\0').map(str::to_owned).collect()
    };
    let args = read_args();
    let settings = env.root.join("state/agents/claude/settings.json");
    assert_eq!(args[..2], ["--settings", settings.to_str().unwrap()]);
    assert_eq!(args[2], "--append-system-prompt");
    assert!(args[3].starts_with("You are running inside tos"), "{args:?}");
    assert!(args[3].contains("walking through one concrete example"), "the rules on explaining: {args:?}");
    assert!(args[3].contains("connect it to that box"), "one box per part: {args:?}");
    assert!(args[3].contains("always measure when it's necessary"), "measuring before answering: {args:?}");
    assert_eq!(args[4..], ["--resume", "--help"], "every argument goes to the agent, --help too");
    let hooks: serde_json::Value = serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
    let command = hooks["hooks"]["PostToolUse"][0]["hooks"][0]["command"].as_str().unwrap();
    assert!(command.ends_with(" hook --agent claude"), "{command}");
    assert_eq!(hooks["hooks"]["SessionStart"][0]["hooks"][0]["command"].as_str(), Some(command));

    // Your own starting instructions, or none.
    fs::create_dir_all(config.join("termos")).unwrap();
    fs::write(config.join("termos/agent-prompt.md"), "Be brief.\n").unwrap();
    launch(&["claude"]);
    assert_eq!(read_args()[3], "Be brief.");
    fs::write(config.join("termos/agent-prompt.md"), "").unwrap();
    launch(&["claude"]);
    assert_eq!(read_args().len(), 2);

    // In the folder of tos chief's issue queue, Claude also tells `tos chief` what happens. Elsewhere it doesn't.
    let queue = env.root.join("queue");
    fs::create_dir_all(&queue).unwrap();
    fs::write(config.join("termos/chief.env"), format!("ISSUES_DIR={}\n", queue.display())).unwrap();
    let ran = Command::new(TOS)
        .arg("claude")
        .current_dir(&queue)
        .envs(env.vars.iter().map(|(k, v)| (k, v)))
        .env("PATH", &path)
        .env("XDG_CONFIG_HOME", &config)
        .output()
        .unwrap();
    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
    let watched = env.root.join("state/agents/claude/settings-issues.json");
    assert_eq!(read_args(), ["--settings", watched.to_str().unwrap()]);
    let hooks: serde_json::Value = serde_json::from_str(&fs::read_to_string(&watched).unwrap()).unwrap();
    let command = hooks["hooks"]["Stop"][0]["hooks"][0]["command"].as_str().unwrap();
    assert!(command.ends_with(" chief hook queue"), "{command}");
    launch(&["claude"]);
    assert_eq!(read_args(), ["--settings", settings.to_str().unwrap()]);
    assert!(!fs::read_to_string(&settings).unwrap().contains("chief hook"));

    // An agent that isn't installed.
    let out = launch(&["grok"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("grok isn't on your PATH"));
}

/// Two tabs run `tos claude` in the same folder, and one did a /clear. After a restart each is back in its own
/// conversation, without a key pressed. Plan: docs/plans/2026-12-29-restart-resumes-claude.md.
#[test]
fn a_restored_tab_resumes_its_own_claude_conversation() {
    use std::os::unix::fs::PermissionsExt;
    let mut env = Env::new("e2e-resume");
    let bin = env.root.join("bin");
    let talks = env.root.join("talks/-work");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(&talks).unwrap();
    // Claude Code's stand-in: each line typed to it is a conversation it goes to, saying so to the hook, as Claude
    // Code does. `run ID` is a Claude that this one runs as a command: another process, in a group of its own.
    let fake = r#"#!/bin/dash
tell() {
  printf '{"hook_event_name":"SessionStart","session_id":"%s","transcript_path":"%s/%s.jsonl","cwd":"/"}' \
    "$2" "$TALKS" "$2" | CLAUDE_PID=$1 "$TOS" hook --agent claude
}
echo "claude got: $*" | tr '\n' ' '
while read -r id nested; do
  case $id in
    run) setsid sleep 5 & sleep 0.3; tell $! "$nested"; echo "ran $nested" ;;
    *) tell $$ "$id"; echo "now in $id" ;;
  esac
done
"#;
    fs::write(bin.join("claude"), fake).unwrap();
    fs::set_permissions(bin.join("claude"), fs::Permissions::from_mode(0o755)).unwrap();
    // macOS has no setsid; perl, which it has, does the same.
    let has_setsid = ["/usr/bin/setsid", "/bin/setsid"].iter().any(|p| Path::new(p).exists());
    if !has_setsid {
        fs::write(bin.join("setsid"), "#!/bin/sh\nexec perl -MPOSIX -e 'POSIX::setsid(); exec @ARGV' \"$@\"\n")
            .unwrap();
        fs::set_permissions(bin.join("setsid"), fs::Permissions::from_mode(0o755)).unwrap();
    }
    env.set("PATH", &format!("{}:/usr/bin:/bin", bin.display()));
    env.set("TALKS", talks.to_str().unwrap());
    env.set("TOS", TOS);
    for id in ["first", "cleared", "second", "nested"] {
        fs::write(talks.join(format!("{id}.jsonl")), "{}\n").unwrap();
    }

    let s = env.attach(150, 40);
    s.wait_for("$");
    let one = env.focused();
    env.tos(&["action", "new-tab"]);
    let two = wait("a second tab", || Some(env.focused()).filter(|p| *p != one));
    env.tos(&["action", "new-tab"]);
    let three = wait("a third tab", || Some(env.focused()).filter(|p| *p != one && *p != two));
    let screen = |pane: u64| env.tos(&["dump-screen", "-p", &pane.to_string()]);
    let say = |pane: u64, line: &str, answer: &str| {
        env.tos(&["action", "write-chars", "-p", &pane.to_string(), &format!("{line}\r")]);
        wait(answer, || screen(pane).contains(answer).then_some(()));
    };
    for pane in [one, two, three] {
        wait("a prompt", || screen(pane).contains('$').then_some(()));
    }
    say(one, &format!("{TOS} claude --model opus 'plan the export'"), "plan the export");
    say(one, "first", "now in first");
    say(one, "cleared", "now in cleared");
    say(one, "run nested", "ran nested");
    say(two, &format!("{TOS} claude"), "claude got");
    say(two, "second", "now in second");
    // Nothing was said in this one, so Claude Code has no transcript of it.
    say(three, &format!("{TOS} claude --verbose"), "claude got");
    say(three, "empty", "now in empty");

    env.tos(&["kill"]);
    s.wait_exit();
    let s = env.attach(150, 40);
    s.wait_for("$");
    let panes: Vec<u64> = env.panes().iter().map(|p| p["id"].as_u64().unwrap()).collect();
    assert_eq!(panes.len(), 3);
    // Long lines wrap on the screen.
    let typed = |pane: u64, what: &str| {
        wait(what, || screen(pane).replace('\n', "").trim_end().ends_with(what).then_some(()));
    };
    // The conversations open by themselves, as `tos claude` again: with tos's settings and instructions. The id is
    // once in the line typed and once among what Claude was given.
    let resumed = |pane: u64, what: &str| {
        wait(what, || {
            let text = screen(pane).replace('\n', "");
            (text.matches(what).count() == 2 && text.contains("claude got: --settings")).then_some(())
        });
    };
    resumed(panes[0], "--resume cleared --model opus");
    resumed(panes[1], "--resume second");
    // Any other command waits for Enter, and so does a Claude with nothing to resume.
    typed(panes[2], " claude --verbose");
    // Restarted before the new Claude has said where it is: what it was told to resume still stands,
    // though it waits for Enter, as tos doesn't know the conversation.
    env.tos(&["kill"]);
    s.wait_exit();
    let s = env.attach(150, 40);
    s.wait_for("$");
    let panes: Vec<u64> = env.panes().iter().map(|p| p["id"].as_u64().unwrap()).collect();
    typed(panes[1], " claude --resume second");
}

/// Plans: docs/plans/2026-11-17-agent-plan-pane.md, docs/plans/2026-11-21-preview-select-copy.md.
#[test]
fn drag_in_the_docs_pane_copies() {
    let env = Env::new("e2e-docscopy");
    let work = env.root.join("work");
    fs::create_dir_all(&work).unwrap();
    fs::write(work.join("plan.md"), "Step one: add the button.\n\nStep two: test it.\n").unwrap();
    let s = env.attach(120, 30);
    s.wait_for("$");
    let agent = env.focused();
    let write =
        serde_json::json!({"cwd": work, "tool_name": "Write", "tool_input": {"file_path": work.join("plan.md")}});
    run_hook(&env, agent, "claude", &write);
    let text = s.wait_for("Step two: test it.");
    let at = |word: &str| {
        let (row, line) = text.lines().enumerate().find(|(_, l)| l.contains(word)).unwrap();
        let col = line[..line.find(word).unwrap()].chars().count();
        (col as u16 + 1, row as u16 + 1)
    };
    // Press on "add", drag to the end of "button.", and let go: the docs pane copies with OSC 52, through tos.
    let ((x0, y0), (x1, y1)) = (at("add the"), at("button."));
    let end = x1 + "button.".len() as u16 - 1;
    s.send(format!("\x1b[<0;{x0};{y0}M\x1b[<32;{end};{y1}M\x1b[<0;{end};{y1}m").as_bytes());
    let clip = wait("clipboard", || s.proxy.clipboard.lock().unwrap().last().cloned());
    assert_eq!(clip, "add the button.");
    s.wait_for("copied 15 characters");
    s.wait_for("Ctrl+c copy · Esc clear");
    // The press focused the docs pane, where Ctrl+c copies it again.
    s.send(b"\x03");
    wait("copied again", || (s.proxy.clipboard.lock().unwrap().len() == 2).then_some(()));
    // v selects whole lines from the top; j adds one and y copies them.
    // (The title still says "Esc clears": following shows the plan alone, as a filter.)
    s.send(b"\x1b");
    s.wait_until("the selection cleared", |t| !t.contains("Ctrl+c copy"));
    s.send(b"v");
    s.wait_for("j/k extend");
    s.send(b"jjy");
    wait("lines copied", || {
        let clip = s.proxy.clipboard.lock().unwrap().last().cloned();
        (clip.as_deref() == Some("Step one: add the button.\n\nStep two: test it.")).then_some(())
    });
    assert!(env.panes().iter().any(|p| p["kind"] == "docs"), "Ctrl+c and y never close the docs pane");
}

/// A drag held below the docs pane, on the status bar, scrolls the open file with no more mouse events, and the
/// selection runs past the first screen. Plan: docs/plans/2026-12-14-docs-pane-drag-scroll.md.
#[test]
fn drag_held_below_the_docs_pane_scrolls_it() {
    let env = Env::new("e2e-docsedge");
    let work = env.root.join("work");
    fs::create_dir_all(&work).unwrap();
    let plan: String = (0..60).map(|i| format!("Step {i:02} done.\n\n")).collect();
    fs::write(work.join("plan.md"), plan).unwrap();
    let s = env.attach(120, 30);
    s.wait_for("$");
    let agent = env.focused();
    let write =
        serde_json::json!({"cwd": work, "tool_name": "Write", "tool_input": {"file_path": work.join("plan.md")}});
    run_hook(&env, agent, "claude", &write);
    let text = s.wait_for("Step 01 done.");
    assert!(!text.contains("Step 30"), "the plan is longer than the pane");
    let (row, line) = text.lines().enumerate().find(|(_, l)| l.contains("Step 01")).unwrap();
    let (x0, y0) = (line[..line.find("Step 01").unwrap()].chars().count() + 1, row + 1);
    // Press on "Step 01" and drag once, onto the status bar (row 30) at the right edge, so lines are taken whole;
    // then hold still there.
    s.send(format!("\x1b[<0;{x0};{y0}M\x1b[<32;120;30M").as_bytes());
    s.wait_for("Step 30 done.");
    s.send(b"\x1b[<0;120;30m");
    let clip = wait("clipboard", || s.proxy.clipboard.lock().unwrap().last().cloned());
    assert!(clip.starts_with("Step 01 done.\n\nStep 02") && clip.contains("Step 30 done."), "{clip}");
}
