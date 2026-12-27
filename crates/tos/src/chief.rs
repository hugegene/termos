//! `tos chief`: the script that hands work to Claude tabs. It watches GitHub and opens a tab for each pull
//! request that needs you. Until 2026-12-27 it was prbot, in a repository of its own.
//!
//! The script is Python (`crates/tos/chief/chief.py`) and travels inside this program, the way the Neovim
//! config does: `tos chief ARGS` writes it to our data folder when the copy there is missing or different,
//! then runs it with `python3`, telling it where this `tos`, the user's settings and its state are. The
//! installer and `tos update` therefore carry it without knowing about it.
//! Plan: docs/plans/2026-12-27-chief-in-termos.md.

use std::ffi::OsString;
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};

use crate::{agents, paths};

const SCRIPT: &str = include_str!("../chief/chief.py");
/// What `tos chief init` copies to the user's settings file. The script looks for it beside itself.
const EXAMPLE_SETTINGS: &str = include_str!("../chief/config.example.env");
/// What the poller copies to the issue queue's folder as its `CLAUDE.md`: how to write an issue.
const ISSUES_GUIDE: &str = include_str!("../chief/issues-CLAUDE.md");
const PYTHON: &str = "python3";

/// What `tos chief` writes and then runs.
struct Launch {
    files: Vec<(PathBuf, &'static str)>,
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
            (script, SCRIPT),
            (data.join("config.example.env"), EXAMPLE_SETTINGS),
            (data.join("issues-CLAUDE.md"), ISSUES_GUIDE),
        ],
        args: all,
        env: vec![
            ("TOS_CHIEF_TOS", tos.into()),
            ("TOS_CHIEF_CONFIG", settings.into()),
            ("TOS_CHIEF_STATE", state.into()),
        ],
    }
}

pub fn run(args: Vec<String>) -> anyhow::Result<()> {
    let launch = plan(
        args,
        &paths::data_dir().join("chief"),
        &paths::config_dir().join("chief.env"),
        &paths::state_dir().join("chief"),
        &agents::tos_path(),
    );
    for (path, text) in &launch.files {
        // Unchanged text isn't written again, so two `tos chief` at once never meet half a file.
        if fs::read_to_string(path).ok().as_deref() == Some(*text) {
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
        }
        let tmp = path.with_extension(format!("tmp{}", std::process::id()));
        fs::write(&tmp, text)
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
                Path::new("/d/chief/issues-CLAUDE.md")
            ]
        );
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
    }
}
