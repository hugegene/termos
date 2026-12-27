//! Which editor `tos edit` and the scrollback's `e` open, in a terminal pane: `$TOS_EDITOR` if set, else Neovim
//! with our notepad-style config, else nano (with its own keys), else `$VISUAL`/`$EDITOR`/`vi`. It also says
//! which it picked, for the tip when Neovim is missing. The finder opened it too, inside its preview pane, until
//! 2026-12-27 (docs/plans/2026-12-27-finder-view-only.md).
//! Plan: docs/plans/2026-11-13-editor-save-keys.md (and its "nano before the default editor").

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use super::pane::SpawnOptions;
use crate::paths;

/// Our Neovim config (Ctrl+s save, Ctrl+e close, opens ready to type), which began as the zellij prototype's.
const NVIM_INIT: &str = include_str!("../../nvim/init.lua");

/// How to install Neovim, for the tip when it's missing.
#[cfg(target_os = "macos")]
const INSTALL_NEOVIM: &str = "brew install neovim";
#[cfg(not(target_os = "macos"))]
const INSTALL_NEOVIM: &str = "package neovim";

/// Which editor `command` picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Editor {
    /// Neovim with our config: Ctrl+s saves, Ctrl+e closes.
    Ours,
    /// `$TOS_EDITOR`, by its program's name, with its own keys.
    Chosen(String),
    /// Neovim isn't installed: nano (or a Mac's pico), `$VISUAL`, `$EDITOR` or vi, by name, with its own keys.
    Fallback(String),
}

/// The tip shown once when Neovim is missing and `fallback` opened instead.
pub fn missing_neovim(fallback: &str) -> String {
    format!("editing in {fallback}: Neovim isn't installed ({INSTALL_NEOVIM}); with it, Ctrl+s saves and Ctrl+e closes")
}

/// A Mac's `nano` is pico since macOS 12.3: `/usr/bin/nano` links to `pico`.
fn is_pico(nano: &Path) -> bool {
    fs::canonicalize(nano).is_ok_and(|p| p.file_name().is_some_and(|n| n == "pico"))
}

/// A command's program name, without its folder: `/usr/bin/vim -p` is `vim`.
fn program_name(command: &[String]) -> String {
    let first = command.first().map(String::as_str).unwrap_or_default();
    Path::new(first).file_name().map_or_else(|| first.to_owned(), |n| n.to_string_lossy().into_owned())
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file())
}

fn find_nvim() -> Option<PathBuf> {
    find_in_path("nvim").or_else(|| {
        let p = PathBuf::from(env::var_os("HOME")?).join(".local/bin/nvim");
        p.is_file().then_some(p)
    })
}

/// Writes the Neovim config to our data folder if it's missing or out of date, and returns its path.
fn nvim_init() -> Option<PathBuf> {
    let path = paths::data_dir().join("nvim/init.lua");
    if fs::read_to_string(&path).ok().as_deref() != Some(NVIM_INIT) {
        fs::create_dir_all(path.parent()?).ok()?;
        fs::write(&path, NVIM_INIT).ok()?;
    }
    Some(path)
}

pub fn command(file: &Path) -> (SpawnOptions, Editor) {
    let cwd = file.parent().map(Path::to_path_buf);
    let file = file.to_string_lossy().into_owned();
    // TOS_EDITOR overrides everything (a command; the file name is added at the end).
    if let Ok(editor) = env::var("TOS_EDITOR")
        && !editor.trim().is_empty()
    {
        let mut command: Vec<String> = editor.split_whitespace().map(str::to_owned).collect();
        let name = program_name(&command);
        command.push(file);
        return (SpawnOptions { cwd, command, env: HashMap::new() }, Editor::Chosen(name));
    }
    if let (Some(nvim), Some(init)) = (find_nvim(), nvim_init()) {
        let mut env = HashMap::new();
        // Same plugin folder the zellij prototype's install.sh fills (render-markdown.nvim, see ~/tfinder).
        env.insert("NVIM_APPNAME".into(), "tfinder-nvim".into());
        let command = vec![nvim.to_string_lossy().into_owned(), "-u".into(), init.to_string_lossy().into_owned(), file];
        return (SpawnOptions { cwd, command, env }, Editor::Ours);
    }
    // Then nano, the editor most systems have, with its own keys and the user's nanorc.
    if let Some(nano) = find_in_path("nano") {
        let name = if is_pico(&nano) { "pico" } else { "nano" };
        let command = vec![nano.to_string_lossy().into_owned(), file];
        return (SpawnOptions { cwd, command, env: HashMap::new() }, Editor::Fallback(name.into()));
    }
    let editor = env::var("VISUAL").or_else(|_| env::var("EDITOR")).unwrap_or_else(|_| "vi".into());
    let mut command: Vec<String> = editor.split_whitespace().map(str::to_owned).collect();
    let name = program_name(&command);
    command.push(file);
    (SpawnOptions { cwd, command, env: HashMap::new() }, Editor::Fallback(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tip_names_the_editor_that_opened() {
        assert!(missing_neovim("vi").starts_with("editing in vi: Neovim isn't installed ("));
    }

    #[test]
    fn a_nano_that_links_to_pico_is_pico() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("pico"), "").unwrap();
        std::os::unix::fs::symlink("pico", dir.path().join("nano")).unwrap();
        assert!(is_pico(&dir.path().join("nano")));
        fs::write(dir.path().join("real-nano"), "").unwrap();
        assert!(!is_pico(&dir.path().join("real-nano")));
    }

    #[test]
    fn program_names_drop_the_folder() {
        let words = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(program_name(&words("/usr/bin/vim -p")), "vim");
        assert_eq!(program_name(&words("micro")), "micro");
        assert_eq!(program_name(&[]), "");
    }
}
