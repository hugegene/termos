//! `tos chief`: the script that hands work to Claude tabs. It watches GitHub and opens a tab for each pull
//! request that needs you. Until 2026-12-27 it was prbot, in a repository of its own.
//!
//! The script is Python (`crates/tos/chief/chief.py`) and travels inside this program, the way the Neovim
//! config does: `tos chief ARGS` writes it to our data folder when the copy there is missing or different,
//! then runs it with `python3`, telling it where this `tos`, the user's settings and its state are. The
//! installer and `tos update` therefore carry it without knowing about it.
//! Plan: docs/plans/2026-12-27-chief-in-termos.md.
//!
//! The script must never run from our data folder without being told those places: beside itself it finds no
//! settings. Two things see to that. A restored session types `tos chief ARGS` where the saved command line is
//! the script's (`typed_command`), and the script itself, started by its file name, starts again through the
//! `tos` named in the file `tos-path` beside it. Plan: docs/plans/2026-12-29-restored-poller-settings.md.

use std::borrow::Cow;
use std::ffi::OsString;
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};

use crate::protocol::Conversation;
use crate::{agents, paths};

const SCRIPT: &str = include_str!("../chief/chief.py");
/// What `tos chief init` copies to the user's settings file. The script looks for it beside itself.
const EXAMPLE_SETTINGS: &str = include_str!("../chief/config.example.env");
/// What the poller copies to the issue queue's folder as its `CLAUDE.md`: how to write an issue.
const ISSUES_GUIDE: &str = include_str!("../chief/issues-CLAUDE.md");
/// Beside the script in our data folder, and nowhere else: the path of the `tos` that wrote it there. By it the
/// script knows that it is our copy, and which `tos` to start again through when it was started without one.
const TOS_PATH_FILE: &str = "tos-path";
const PYTHON: &str = "python3";

/// What `tos chief` writes and then runs.
struct Launch {
    files: Vec<(PathBuf, Cow<'static, str>)>,
    args: Vec<OsString>,
    env: Vec<(&'static str, OsString)>,
}

/// How to run the script with `args`: its files go in `data`, the user's settings are the file `settings`,
/// what it writes as it runs goes in `state`, and `tos` is the program it starts tabs and hooks with.
fn plan(args: Vec<String>, data: &Path, settings: &Path, state: &Path, tos: &Path) -> Launch {
    let script = data.join("chief.py");
    let mut all: Vec<OsString> = vec![script.clone().into()];
    all.extend(args.into_iter().map(OsString::from));
    Launch {
        files: vec![
            (script, SCRIPT.into()),
            (data.join("config.example.env"), EXAMPLE_SETTINGS.into()),
            (data.join("issues-CLAUDE.md"), ISSUES_GUIDE.into()),
            (data.join(TOS_PATH_FILE), format!("{}\n", tos.display()).into()),
        ],
        args: all,
        env: vec![
            ("TOS_CHIEF_TOS", tos.into()),
            ("TOS_CHIEF_CONFIG", settings.into()),
            ("TOS_CHIEF_STATE", state.into()),
        ],
    }
}

/// Where the script and the files beside it go.
fn data_folder() -> PathBuf {
    paths::data_dir().join("chief")
}

/// What a restored session types in place of a saved command line that is the script running: `tos chief ARGS`
/// for `python3 <our data folder>/chief/chief.py ARGS`.
///
/// A pane is saved with the command line of the program in its foreground. A `tos chief poll` that a shell
/// started has become Python by then, so that is what is saved: the script's file and its arguments, without
/// the three variables `tos chief` gave it. Typed back as it stands, the poller would start with no settings.
///
/// An issue's tab whose Claude was in `conversation` goes back to it: `tos chief run-issue FILE --resume ID`.
pub fn typed_command(cmd: &[String], conversation: Option<&Conversation>) -> Option<Vec<String>> {
    let typed = typed(cmd, &data_folder().join("chief.py"), &agents::tos_path());
    let Some(conversation) = conversation else { return typed };
    resuming(typed.as_deref().unwrap_or(cmd), agents::resumable(conversation)).or(typed)
}

/// `tos chief run-issue FILE`, resuming conversation `id` instead of any it resumed before. Without an `id`
/// (nothing was said yet) it starts the issue. `None` if `cmd` is another command.
fn resuming(cmd: &[String], id: Option<&str>) -> Option<Vec<String>> {
    let [_, chief, run_issue, file, ..] = cmd else { return None };
    if chief != "chief" || run_issue != "run-issue" {
        return None;
    }
    let mut typed = cmd[..3].to_vec();
    typed.push(file.clone());
    typed.extend(id.into_iter().flat_map(|id| ["--resume".to_owned(), id.to_owned()]));
    Some(typed)
}

/// Whether `typed`, a command that `typed_command` has been through, is the poller: `tos chief poll`, with any
/// options but `--once`, which looks once and ends. A restored session runs it without waiting for Enter.
/// Plan: docs/plans/2026-12-30-restored-poller-starts.md.
pub fn is_poller(typed: &[String]) -> bool {
    let [tos, chief, poll, options @ ..] = typed else { return false };
    Path::new(tos).file_name().is_some_and(|name| name == "tos")
        && chief == "chief"
        && poll == "poll"
        && !options.iter().any(|o| o == "--once")
}

fn typed(cmd: &[String], script: &Path, tos: &Path) -> Option<Vec<String>> {
    let [python, file, args @ ..] = cmd else { return None };
    // What runs the script: `python3` as we start it, or the name it gives itself, such as `python3.12` or
    // macOS's `…/Python`. Anything else with the script as its first argument is reading it, not running it.
    let name = Path::new(python).file_name()?.to_string_lossy().to_lowercase();
    if !name.starts_with("python") || Path::new(file) != script {
        return None;
    }
    let mut typed = vec![tos.to_string_lossy().into_owned(), "chief".to_owned()];
    typed.extend(args.iter().cloned());
    Some(typed)
}

pub fn run(args: Vec<String>) -> anyhow::Result<()> {
    let launch = plan(
        args,
        &data_folder(),
        &paths::config_dir().join("chief.env"),
        &paths::state_dir().join("chief"),
        &agents::tos_path(),
    );
    for (path, text) in &launch.files {
        // Unchanged text isn't written again, so two `tos chief` at once never meet half a file.
        if fs::read_to_string(path).ok().as_deref() == Some(text.as_ref()) {
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
        }
        let tmp = path.with_extension(format!("tmp{}", std::process::id()));
        fs::write(&tmp, text.as_ref())
            .and_then(|()| fs::rename(&tmp, path))
            .with_context(|| format!("writing {}", path.display()))?;
    }
    let err = std::process::Command::new(PYTHON).args(&launch.args).envs(launch.env).exec();
    if err.kind() == std::io::ErrorKind::NotFound {
        bail!("tos chief is a Python script and needs Python 3.9 or newer: {PYTHON} isn't on your PATH");
    }
    Err(err).with_context(|| format!("starting {PYTHON}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_runs_from_the_data_folder_and_is_told_where_things_are() {
        let launch = plan(
            vec!["new-job".into(), "review".into(), "487".into()],
            Path::new("/d/chief"),
            Path::new("/c/chief.env"),
            Path::new("/s/chief"),
            Path::new("/bin/tos"),
        );
        assert_eq!(launch.args, ["/d/chief/chief.py", "new-job", "review", "487"]);
        let files: Vec<&Path> = launch.files.iter().map(|(path, _)| path.as_path()).collect();
        assert_eq!(
            files,
            [
                Path::new("/d/chief/chief.py"),
                Path::new("/d/chief/config.example.env"),
                Path::new("/d/chief/issues-CLAUDE.md"),
                Path::new("/d/chief/tos-path")
            ]
        );
        // The last one says which `tos` wrote the others.
        assert_eq!(launch.files[3].1, "/bin/tos\n");
        let env: Vec<(&str, &str)> = launch.env.iter().map(|(k, v)| (*k, v.to_str().unwrap())).collect();
        assert_eq!(
            env,
            [("TOS_CHIEF_TOS", "/bin/tos"), ("TOS_CHIEF_CONFIG", "/c/chief.env"), ("TOS_CHIEF_STATE", "/s/chief")]
        );
    }

    /// The script reads these three names; a rename on one side only would send it back to its own folder.
    #[test]
    fn the_script_reads_the_variables_this_sets() {
        for name in ["TOS_CHIEF_TOS", "TOS_CHIEF_CONFIG", "TOS_CHIEF_STATE"] {
            assert!(SCRIPT.contains(&format!("os.environ.get(\"{name}\")")), "{name}");
        }
        assert!(SCRIPT.contains("os.path.join(HERE, \"config.example.env\")"));
        assert!(SCRIPT.contains("os.path.join(HERE, \"issues-CLAUDE.md\")"));
        assert!(SCRIPT.contains(&format!("os.path.join(HERE, \"{TOS_PATH_FILE}\")")));
    }

    /// A poller that a shell started is saved as Python's command line. A restored session types the command
    /// that tells the script where its settings are.
    #[test]
    fn the_scripts_command_line_is_typed_back_as_tos_chief() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let typed = |a: &[&str]| typed(&args(a), Path::new("/d/chief/chief.py"), Path::new("/bin/t os/tos"));
        assert_eq!(typed(&["python3", "/d/chief/chief.py", "poll"]), Some(args(&["/bin/t os/tos", "chief", "poll"])));
        assert_eq!(
            typed(&["/usr/bin/python3.12", "/d/chief/chief.py", "run-issue", "/q/doing/a b.md"]),
            Some(args(&["/bin/t os/tos", "chief", "run-issue", "/q/doing/a b.md"]))
        );
        // As macOS names a framework's Python.
        let python = "/Library/Frameworks/Python.framework/Versions/3.12/Resources/Python.app/Contents/MacOS/Python";
        assert_eq!(typed(&[python, "/d/chief/chief.py", "poll"]), Some(args(&["/bin/t os/tos", "chief", "poll"])));
        // Another copy of the script (the repository's, a test's) reads the settings beside itself.
        assert_eq!(typed(&["python3", "/src/termos/crates/tos/chief/chief.py", "poll"]), None);
        // Reading the script isn't running it; and what already goes through `tos chief` stays as it is.
        assert_eq!(typed(&["less", "/d/chief/chief.py"]), None);
        assert_eq!(typed(&["/bin/tos", "chief", "poll"]), None);
        assert_eq!(typed(&["python3"]), None);
        assert_eq!(typed(&[]), None);
    }

    #[test]
    fn the_poller_is_told_from_other_commands() {
        let poller = |line: &str| is_poller(&line.split(' ').map(str::to_owned).collect::<Vec<_>>());
        assert!(poller("/home/me/.local/bin/tos chief poll"));
        assert!(poller("tos chief poll --dry-run --since 2026-12-01"));
        assert!(!poller("tos chief poll --once"), "it isn't there to stay");
        assert!(!poller("tos chief run-issue /q/doing/a.md"));
        assert!(!poller("tos chief run review a/b 4"));
        assert!(!poller("make chief poll"));
        assert!(!poller("tos"));
    }

    #[test]
    fn an_issues_tab_is_typed_back_with_its_conversation() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let first = args(&["/bin/tos", "chief", "run-issue", "/q/doing/a.md"]);
        let resumed = args(&["/bin/tos", "chief", "run-issue", "/q/doing/a.md", "--resume", "7c1e"]);
        assert_eq!(resuming(&first, Some("7c1e")), Some(resumed.clone()));
        // Restarted again after a /clear: only the new conversation. With nothing said, the issue starts again.
        let cleared = args(&["/bin/tos", "chief", "run-issue", "/q/doing/a.md", "--resume", "91ab"]);
        assert_eq!(resuming(&resumed, Some("91ab")), Some(cleared));
        assert_eq!(resuming(&resumed, None), Some(first));
        // The poller and a pull request's tab have no conversation to go back to.
        assert_eq!(resuming(&args(&["/bin/tos", "chief", "poll"]), Some("7c1e")), None);
        assert_eq!(resuming(&args(&["/bin/tos", "chief", "run", "review", "a/b", "4"]), Some("7c1e")), None);
        assert!(SCRIPT.contains("s.add_argument(\"--resume\""), "the script takes the option");
    }

    /// An issue's tab runs `tos claude` with the script's own settings file, which replaces the launcher's, so
    /// the script writes the docs pane's hook itself. Both must name the same tools.
    #[test]
    fn the_script_gives_an_issues_tab_the_docs_panes_hook_as_the_launcher_writes_it() {
        let launch = agents::plan(agents::Agent::Claude, Vec::new(), None, "tos hook --agent claude", Path::new("/s"));
        let settings: serde_json::Value = serde_json::from_str(&launch.files[0].1).unwrap();
        let hook = &settings["hooks"]["PostToolUse"][0];
        let matcher = hook["matcher"].as_str().unwrap();
        assert!(
            SCRIPT.contains(&format!("s[\"hooks\"][\"PostToolUse\"] = [{{\"matcher\": \"{matcher}\"")),
            "{matcher}"
        );
        assert!(SCRIPT.contains("\"hook\", \"--agent\", \"claude\""));
        assert_eq!(hook["hooks"][0]["timeout"], 10);
        // And the hook that says which conversation is open.
        assert!(settings["hooks"]["SessionStart"].is_array());
        assert!(SCRIPT.contains("s[\"hooks\"][\"SessionStart\"]"));
    }
}
