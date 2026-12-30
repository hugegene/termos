//! `tos claude`, `tos codex` and the other agent launchers, and `tos hook`, which their hooks run.
//!
//! A launcher starts the agent with two additions for that session only, and writes nothing to the agent's own
//! files: a hook that runs `tos hook` after the agent writes a file or runs a shell command, and a few lines
//! added to its system prompt.
//! `tos hook` reads the tool call the agent hands it, and sends each Markdown file written inside the agent's
//! working folder to the docs pane of the agent's tab (`tos action add-doc`): the files the call names by path,
//! and the files a shell command names that changed while it ran.
//! Claude's hook also runs when a conversation starts, and tells the session which one it is, so that a restored
//! session can resume it (docs/plans/2026-12-29-restart-resumes-claude.md).
//! Plans: docs/plans/2026-11-17-agent-plan-pane.md and docs/plans/2026-12-23-docs-pane-shell-writes.md; flags:
//! docs/findings/2026-11-21-agent-launch-flags.md.

use std::ffi::OsString;
use std::io::{Read, Write};
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs};

use anyhow::{Context, bail};
use serde_json::{Value, json};

use crate::client;
use crate::paths;
use crate::protocol::{CliAction, Command, Conversation};

/// The agents `tos` can start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Agent {
    /// Claude Code (`claude`)
    Claude,
    /// OpenAI Codex CLI (`codex`)
    Codex,
    /// Google Antigravity CLI (`agy`)
    Agy,
    /// Cursor CLI (`agent`)
    #[value(name = "agent")]
    Cursor,
    /// xAI Grok Build (`grok`)
    Grok,
    /// Gemini CLI (`gemini`)
    Gemini,
}

impl Agent {
    /// The agent's own command.
    pub fn program(self) -> &'static str {
        match self {
            Agent::Claude => "claude",
            Agent::Codex => "codex",
            Agent::Agy => "agy",
            Agent::Cursor => "agent",
            Agent::Grok => "grok",
            Agent::Gemini => "gemini",
        }
    }
}

/// What the agent is told at the start, unless `agent-prompt.md` says otherwise: where it runs, how to explain
/// (the user's rules, 2026-11-23; one box per part, 2026-12-26), then to measure before answering (2026-12-26).
pub const DEFAULT_PROMPT: &str = "You are running inside tos, a terminal workspace. Markdown (.md) files that you \
create or edit inside the current working folder are shown to the user in a pane beside this session, so write \
plans, notes and reports as .md files in this folder when that helps the user follow your work.

When you explain something, in your replies and in the files you write:
- Draw relationships as plain-text (ASCII) diagrams in fenced code blocks: one box for each logically separate \
part (such as a process, module, file, service or machine), and numbered arrows labelled with what travels for \
each step of a request or data flow. Draw each part once: when a second arrow goes to or from a part that \
already has a box, connect it to that box instead of drawing the part again.
- Explain by walking through one concrete example step by step, such as a real file, command, input or \
request, rather than only stating the general rule.
- Don't use short forms to refer to things: no abbreviations or names you coined, and no bare references such \
as \"option B\", \"step 3\" or \"the fix above\" without saying what they are. Name things in full.
- Keep each reply self-contained: someone who reads only that reply should understand it without the earlier \
conversation or other files, so restate the context and the names it relies on.

Before you answer, always measure when it's necessary: when the answer depends on a fact that you can check \
and don't already know, such as a timing, a size, a version, how a tool behaves or what the current code does. \
Run the command or read the file instead of answering from memory or guessing.";

/// Folders of the agents' own state. Files there never show, even inside the working folder: Claude's memory
/// lives in `~/.claude/projects/<project>/memory/`, for example.
const AGENT_DIRS: [&str; 5] = [".claude", ".codex", ".gemini", ".cursor", ".grok"];

/// The time allowed between a shell command's end and its hook's start. Measured at 19 milliseconds for Claude
/// Code (docs/findings/2026-12-23-claude-bash-hook-payload.md); the rest is to spare.
const HOOK_DELAY: Duration = Duration::from_secs(2);
/// How far back a file may have changed and still count as written by a shell command, when the agent doesn't
/// say how long the command ran (an estimate, to tune).
const UNTIMED_COMMAND: Duration = Duration::from_secs(10);
/// The most words of one shell command that are looked up as files.
const MAX_WORDS: usize = 256;

/// The starting instructions: `agent-prompt.md` beside `config.kdl` if it exists (empty means none), else the
/// default.
fn prompt() -> Option<String> {
    match fs::read_to_string(paths::config_dir().join("agent-prompt.md")) {
        Ok(text) => Some(text.trim().to_owned()).filter(|t| !t.is_empty()),
        Err(_) => Some(DEFAULT_PROMPT.to_owned()),
    }
}

/// The `tos` that hooks should run: the installer's `~/.local/bin/tos` if that's this program, since it
/// follows `tos update`; else this program's own path.
pub(crate) fn tos_path() -> PathBuf {
    let exe = env::current_exe().unwrap_or_else(|_| PathBuf::from("tos"));
    let link = env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/bin/tos"));
    match link {
        Some(link) if link.canonicalize().ok() == exe.canonicalize().ok() => link,
        _ => exe,
    }
}

/// Quotes a word for `sh -c`, which is how agents run hook commands.
fn sh_quote(word: &str) -> String {
    if !word.is_empty() && word.chars().all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c)) {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// A TOML basic string, for Codex's `-c key=value`.
fn toml_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// How to start an agent: the files to write first, then the program, its arguments and environment.
#[derive(Debug, PartialEq)]
pub struct Launch {
    pub files: Vec<(PathBuf, String)>,
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default() + "\n"
}

/// Claude-style hooks: `{"hooks": {EVENT: [{"matcher": M, "hooks": [{"type": "command", "command": C}]}]}}`.
fn claude_style(event: &str, matcher: &str, hook: &str) -> Value {
    json!({ "hooks": { event: [ { "matcher": matcher, "hooks": [ { "type": "command", "command": hook, "timeout": 10 } ] } ] } })
}

/// The settings file `tos claude` gives Claude Code. Its path in a command line says that `tos claude` made it.
fn claude_settings(dir: &Path) -> PathBuf {
    dir.join("claude/settings.json")
}

/// The one it gives Claude Code in the folder of `tos chief`'s issue queue. `chief.py` knows those tabs by this path
/// in their command line.
fn queue_settings(dir: &Path) -> PathBuf {
    dir.join("claude/settings-issues.json")
}

/// The folder of `tos chief`'s issue queue: `ISSUES_DIR` in the user's `chief.env`, read as the script reads it.
fn issues_dir(settings: &str, home: &Path) -> Option<PathBuf> {
    let value = settings
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .rfind(|(key, _)| key.trim() == "ISSUES_DIR")?
        .1
        .trim();
    let quoted = |q: char| value.strip_prefix(q).and_then(|v| v.strip_suffix(q));
    let value = quoted('"').or_else(|| quoted('\'')).unwrap_or(value).trim();
    match value.strip_prefix('~') {
        _ if value.is_empty() => None,
        Some(rest) if rest.is_empty() || rest.starts_with('/') => Some(home.join(rest.trim_start_matches('/'))),
        _ => Some(value.into()),
    }
}

/// Whether `tos claude` is being started in the issue queue's folder.
fn in_issue_queue() -> bool {
    let folder = || {
        let settings = fs::read_to_string(paths::config_dir().join("chief.env")).ok()?;
        let queue = issues_dir(&settings, &PathBuf::from(env::var_os("HOME")?))?;
        Some(queue.canonicalize().ok()? == env::current_dir().ok()?.canonicalize().ok()?)
    };
    folder().unwrap_or(false)
}

/// Adds `chief_hook` to a Claude `launch` in the issue queue's folder, by which `tos chief` clears or closes the tab
/// once an issue is written. In a settings file of its own, so that other Claudes don't run it.
/// Plan: docs/plans/2026-12-30-clear-issue-writing-tabs.md.
fn watch_queue(launch: &mut Launch, chief_hook: &str, dir: &Path) {
    let (path, text) = &mut launch.files[0];
    let mut settings: Value = serde_json::from_str(text).unwrap_or_default();
    let hook = json!({ "type": "command", "command": chief_hook, "timeout": 10 });
    for event in ["SessionStart", "UserPromptSubmit", "Stop"] {
        let entry = json!({ "hooks": [hook] });
        match settings["hooks"][event].as_array_mut() {
            Some(entries) => entries.push(entry),
            None => settings["hooks"][event] = json!([entry]),
        }
    }
    if let Some(hooks) = settings["hooks"]["PostToolUse"][0]["hooks"].as_array_mut() {
        hooks.push(hook);
    }
    *path = queue_settings(dir);
    *text = pretty(&settings);
    launch.args[1] = path.to_string_lossy().into_owned();
}

/// How to start `agent` with `args`, its hook running `hook`, its files kept in `dir`.
pub fn plan(agent: Agent, args: Vec<String>, prompt: Option<&str>, hook: &str, dir: &Path) -> Launch {
    let mut files = Vec::new();
    let mut env = Vec::new();
    let mut first: Vec<String> = Vec::new();
    let path = |p: &Path| p.to_string_lossy().into_owned();
    match agent {
        Agent::Claude => {
            let settings = claude_settings(dir);
            // `Bash` too: an agent also writes files with `cat > x.md <<'E'`, `sed -i` and the like.
            let mut hooks = claude_style("PostToolUse", "Write|Edit|MultiEdit|Bash", hook);
            // Every conversation that comes on the screen: a new one, and after /clear, /resume and /branch.
            hooks["hooks"]["SessionStart"] =
                json!([ { "hooks": [ { "type": "command", "command": hook, "timeout": 10 } ] } ]);
            files.push((settings.clone(), pretty(&hooks)));
            first.extend(["--settings".into(), path(&settings)]);
            if let Some(p) = prompt {
                first.extend(["--append-system-prompt".into(), p.to_owned()]);
            }
        }
        Agent::Codex => {
            // No matcher: every tool. Codex edits files with `apply_patch`, which may come as a shell command, or
            // with any other shell command, and `tos hook` only acts on .md files anyway.
            let hooks = format!(
                "hooks.PostToolUse=[{{hooks=[{{type=\"command\",command={},timeout=10}}]}}]",
                toml_string(hook)
            );
            first.extend(["-c".into(), hooks]);
            if let Some(p) = prompt {
                first.extend(["-c".into(), format!("developer_instructions={}", toml_string(p))]);
            }
        }
        Agent::Agy => {
            // agy's hooks are named; "*" matches every tool, since its edit tools' names aren't all known.
            let settings = dir.join("agy/settings.json");
            let hooks = json!({ "hooks": { "tos-docs": { "PostToolUse": [
                { "matcher": "*", "hooks": [ { "type": "command", "command": hook, "timeout": 10 } ] } ] } } });
            files.push((settings.clone(), pretty(&hooks)));
            first.extend(["--settings".into(), path(&settings)]);
        }
        Agent::Cursor => {
            let plugin = dir.join("cursor-plugin");
            let manifest = json!({ "name": "tos-docs", "version": "1.0.0",
                "description": "Shows the Markdown files the agent writes in tos's docs pane" });
            files.push((plugin.join(".cursor-plugin/plugin.json"), pretty(&manifest)));
            let hooks = json!({ "version": 1, "hooks": { "afterFileEdit": [ { "command": hook } ] } });
            files.push((plugin.join("hooks/hooks.json"), pretty(&hooks)));
            first.extend(["--plugin-dir".into(), path(&plugin)]);
        }
        Agent::Grok => {
            let plugin = dir.join("grok-plugin");
            let manifest = json!({ "name": "tos-docs", "version": "1.0.0",
                "description": "Shows the Markdown files the agent writes in tos's docs pane" });
            files.push((plugin.join("plugin.json"), pretty(&manifest)));
            files.push((plugin.join("hooks/hooks.json"), pretty(&claude_style("PostToolUse", "Edit|Write", hook))));
            first.extend(["--plugin-dir".into(), path(&plugin)]);
            if let Some(p) = prompt {
                first.extend(["--rules".into(), p.to_owned()]);
            }
        }
        Agent::Gemini => {
            // A system settings file that holds only hooks: Gemini adds hook lists from every settings file to
            // each other, so the user's own hooks still run.
            let settings = dir.join("gemini/settings.json");
            let tools = "write_file|replace|run_shell_command";
            files.push((settings.clone(), pretty(&claude_style("AfterTool", tools, hook))));
            env.push(("GEMINI_CLI_SYSTEM_SETTINGS_PATH".into(), path(&settings)));
        }
    }
    first.extend(args);
    Launch { files, program: agent.program().to_owned(), args: first, env }
}

/// `tos claude` and the others: writes the hook's files, then becomes the agent.
pub fn launch(agent: Agent, args: Vec<String>) -> anyhow::Result<()> {
    let hook = format!("{} hook --agent {}", sh_quote(&tos_path().to_string_lossy()), agent.program());
    let dir = paths::state_dir().join("agents");
    let prompt = prompt();
    let mut launch = plan(agent, args, prompt.as_deref(), &hook, &dir);
    if agent == Agent::Claude && in_issue_queue() {
        watch_queue(&mut launch, &format!("{} chief hook queue", sh_quote(&tos_path().to_string_lossy())), &dir);
    }
    for (path, text) in &launch.files {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
        }
        // Unchanged text isn't written again, so two launches at once never meet half a file.
        if fs::read_to_string(path).ok().as_deref() != Some(text.as_str()) {
            let tmp = path.with_extension(format!("tmp{}", std::process::id()));
            fs::write(&tmp, text)
                .and_then(|()| fs::rename(&tmp, path))
                .with_context(|| format!("writing {}", path.display()))?;
        }
    }
    let err = std::process::Command::new(&launch.program).args(&launch.args).envs(launch.env).exec();
    if err.kind() == std::io::ErrorKind::NotFound {
        bail!("{} isn't on your PATH", launch.program);
    }
    Err(err).with_context(|| format!("starting {}", launch.program))
}

// ----- restoring -----

/// Claude Code's options (2.1.358, `claude --help`) that take the next word as their value.
const TAKES_WORD: [&str; 24] = [
    "--agent",
    "--agents",
    "--append-system-prompt",
    "--append-system-prompt-file",
    "--autocompact",
    "--debug-file",
    "--effort",
    "--environment",
    "--fallback-model",
    "--input-format",
    "--json-schema",
    "--max-budget-usd",
    "--model",
    "-n",
    "--name",
    "--output-format",
    "--permission-mode",
    "--permission-prompts",
    "--plugin-dir",
    "--plugin-url",
    "--setting-sources",
    "--settings",
    "--system-prompt",
    "--system-prompt-snapshot",
];
/// Those that take it only if it isn't an option.
const MAY_TAKE_WORD: [&str; 4] = ["-d", "--debug", "--prompt-suggestions", "--remote-control"];
/// Those that take every word up to the next option.
const TAKES_WORDS: [&str; 9] = [
    "--add-dir",
    "--allowedTools",
    "--allowed-tools",
    "--betas",
    "--disallowedTools",
    "--disallowed-tools",
    "--file",
    "--mcp-config",
    "--tools",
];
/// Those that choose a conversation or make a worktree for a new one, with or without a value. Resuming by id
/// replaces them, and goes back to the conversation's worktree by itself.
const CHOOSES: [&str; 12] = [
    "-c",
    "--continue",
    "-r",
    "--resume",
    "--session-id",
    "--fork-session",
    "--from-pr",
    "--teleport",
    "-w",
    "--worktree",
    "--tmux",
    "--cloud",
];

/// The id to resume `conversation` by, or `None` if nothing was said in it: Claude Code then has no transcript
/// of it, and `--resume` would fail. The transcript is also looked for beside its folder, under the other
/// folders Claude Code keeps conversations of, in case it moved.
pub fn resumable(conversation: &Conversation) -> Option<&str> {
    let Conversation { id, transcript } = conversation;
    if id.is_empty() || id.starts_with('-') {
        return None;
    }
    let elsewhere = || {
        let projects = transcript.parent()?.parent()?;
        let name = transcript.file_name()?;
        fs::read_dir(projects).ok()?.flatten().find(|project| project.path().join(name).is_file())
    };
    (transcript.is_file() || elsewhere().is_some()).then_some(id)
}

/// What a restored session types in place of a saved command line that `tos claude` made: `tos claude ARGS`,
/// which gives Claude its hooks and instructions again. If `conversation` was open, it resumes that one.
pub fn typed_command(cmd: &[String], conversation: Option<&Conversation>) -> Option<Vec<String>> {
    let dir = paths::state_dir().join("agents");
    let prompted = prompt().is_some();
    let args = [claude_settings(&dir), queue_settings(&dir)]
        .iter()
        .find_map(|settings| launched_args(cmd, settings, prompted))?;
    let mut typed = vec![tos_path().to_string_lossy().into_owned(), "claude".to_owned()];
    // `-p` answers one prompt and exits, so there's no conversation to go back to.
    let once = args.iter().any(|a| a == "-p" || a == "--print");
    match conversation.filter(|_| !once) {
        Some(conversation) => {
            typed.extend(resumable(conversation).into_iter().flat_map(|id| ["--resume".to_owned(), id.to_owned()]));
            typed.extend(lasting_args(args));
        }
        None => typed.extend(args.iter().cloned()),
    }
    Some(typed)
}

/// The arguments the user gave `tos claude`, from the command line it became: those after tos's own.
/// `prompted`: tos adds instructions, so the first `--append-system-prompt` is its own.
fn launched_args<'a>(cmd: &'a [String], settings: &Path, prompted: bool) -> Option<&'a [String]> {
    // `claude --settings FILE …`, or `node …/claude --settings FILE …` where Claude Code is a script.
    let at = cmd.iter().take(3).position(|a| a == "--settings").filter(|at| *at > 0)?;
    if Path::new(cmd.get(at + 1)?) != settings {
        return None;
    }
    match &cmd[at + 2..] {
        [flag, _, rest @ ..] if prompted && flag == "--append-system-prompt" => Some(rest),
        rest => Some(rest),
    }
}

/// `args` without what was only for the start of the conversation: the prompt, which was sent, and the options
/// in `CHOOSES`. A word after an option we don't know counts as a prompt: if it was the option's value, Claude
/// says so, which is better than a prompt sent twice.
fn lasting_args(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut args = args.iter().peekable();
    while let Some(arg) = args.next() {
        if arg == "--" {
            break; // the prompt follows
        }
        let name = arg.split_once('=').map_or(arg.as_str(), |(name, _)| name);
        if !arg.starts_with('-') || CHOOSES.contains(&name) {
            continue; // the prompt, or the value of an option that was left out
        }
        out.push(arg.clone());
        if TAKES_WORD.contains(&arg.as_str()) {
            out.extend(args.next().cloned());
        } else if MAY_TAKE_WORD.contains(&arg.as_str()) {
            out.extend(args.next_if(|a| !a.starts_with('-')).cloned());
        } else if TAKES_WORDS.contains(&arg.as_str()) {
            while let Some(word) = args.next_if(|a| !a.starts_with('-')) {
                out.push(word.clone());
            }
        }
    }
    out
}

// ----- tos hook -----

/// The parts of a hook's JSON that hold the tool's input, for each agent's shape: Claude, Codex, Gemini, Grok
/// (`tool_input`), agy (`toolCall.args`), Copilot (`toolArgs`) and Cursor's `afterFileEdit` (`file_path` at the
/// top).
fn tool_inputs(payload: &Value) -> Vec<&Value> {
    let mut out: Vec<&Value> =
        [&payload["tool_input"], &payload["toolInput"], &payload["toolCall"]["args"], &payload["toolArgs"]]
            .into_iter()
            .filter(|v| !v.is_null())
            .collect();
    for key in ["file_path", "filePath", "path"] {
        if payload[key].is_string() {
            out.push(&payload[key]);
        }
    }
    out
}

/// Every file a tool call names as written: string values under keys that mention a path or file, and the
/// files in an `apply_patch` patch (`*** Add File: x`, `*** Update File: x`, `*** Move to: x`).
pub fn named_files(payload: &Value) -> Vec<String> {
    fn walk(v: &Value, key_is_path: bool, out: &mut Vec<String>) {
        match v {
            Value::String(s) => {
                if key_is_path && !s.contains('\n') {
                    out.push(s.clone());
                }
                for line in s.lines() {
                    let line = line.trim_start();
                    for head in ["*** Add File: ", "*** Update File: ", "*** Move to: "] {
                        if let Some(file) = line.strip_prefix(head) {
                            out.push(file.trim().to_owned());
                        }
                    }
                }
            }
            Value::Array(items) => items.iter().for_each(|i| walk(i, key_is_path, out)),
            Value::Object(map) => {
                for (k, v) in map {
                    let k = k.to_ascii_lowercase();
                    walk(v, k.contains("path") || k.contains("file"), out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for input in tool_inputs(payload) {
        walk(input, input.is_string(), &mut out);
    }
    out.dedup();
    out
}

/// The text of the shell commands in a tool call: strings, and lists of strings, under keys that mention a
/// command (`command`, `cmd`, agy's `command_line`).
pub fn command_texts(payload: &Value) -> Vec<String> {
    fn walk(v: &Value, is_command: bool, out: &mut Vec<String>) {
        match v {
            Value::String(s) if is_command => out.push(s.clone()),
            Value::Array(items) => items.iter().for_each(|i| walk(i, is_command, out)),
            Value::Object(map) => {
                for (k, v) in map {
                    let k = k.to_ascii_lowercase();
                    walk(v, k.contains("command") || k.contains("cmd"), out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for input in tool_inputs(payload) {
        walk(input, false, &mut out);
    }
    out
}

/// The words of a shell command that look like Markdown files: those ending in `.md` or `.markdown`. A word
/// ends at a blank, a quote or a shell operator, so `> x.md`, `--output=x.md` and `"x.md"` all name `x.md`, and
/// a name with a blank in it is missed. At most `MAX_WORDS`, each once.
pub fn markdown_words(command: &str) -> Vec<String> {
    const ENDS: &str = "\"'`;|&<>()[]{}=,*?$!#";
    let mut out: Vec<String> = Vec::new();
    for word in command.split(|c: char| c.is_whitespace() || ENDS.contains(c)) {
        let lower = word.to_ascii_lowercase();
        let named = [".md", ".markdown"].iter().any(|ext| lower.len() > ext.len() && lower.ends_with(ext));
        if named && !out.iter().any(|w| w == word) {
            out.push(word.to_owned());
            if out.len() == MAX_WORDS {
                break;
            }
        }
    }
    out
}

/// When the tool call began, as near as its payload says, less `HOOK_DELAY`. Claude Code gives the time the call
/// ran (`duration_ms`); for an agent that doesn't, it's taken to be `UNTIMED_COMMAND`.
pub fn began(payload: &Value, now: SystemTime) -> SystemTime {
    let ran = match payload["duration_ms"].as_f64() {
        Some(ms) if ms >= 0.0 => Duration::from_millis(ms.min(1e12) as u64),
        _ => UNTIMED_COMMAND,
    };
    now.checked_sub(ran + HOOK_DELAY).unwrap_or(UNIX_EPOCH)
}

/// When `file` last changed, in its content (mtime) or in its name and attributes (ctime, which `mv` moves and
/// mtime doesn't), and when it was created, if the file system says.
fn times(file: &Path) -> Option<(SystemTime, Option<SystemTime>)> {
    let meta = fs::metadata(file).ok()?;
    let secs = u64::try_from(meta.ctime()).ok()?;
    let ctime = UNIX_EPOCH + Duration::new(secs, u32::try_from(meta.ctime_nsec()).unwrap_or(0));
    let changed = meta.modified().map_or(ctime, |mtime| mtime.max(ctime));
    Some((changed, meta.created().ok()))
}

/// The Markdown files a tool call wrote, in the order to show them: the docs pane, while following, ends on the
/// last. First the files the call names by path (`Write`, `Edit`, a patch). Then, for a shell command, the files
/// its text names that changed at or after `since`, when the command began: a file it only read stays out.
/// The files it created go last, so a new file outranks an old one edited a moment later.
pub fn written(payload: &Value, folders: &[PathBuf], homes: &[PathBuf], since: SystemTime) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for raw in named_files(payload) {
        if let Some(file) = keep(&raw, folders, homes).filter(|f| !out.contains(f)) {
            out.push(file);
        }
    }
    let mut by_shell: Vec<(bool, SystemTime, PathBuf)> = Vec::new();
    for word in command_texts(payload).iter().flat_map(|command| markdown_words(command)) {
        let Some(file) = keep(&word, folders, homes) else { continue };
        if out.contains(&file) || by_shell.iter().any(|(_, _, f)| *f == file) {
            continue;
        }
        let Some((changed, created)) = times(&file) else { continue };
        if changed >= since {
            by_shell.push((created.is_some_and(|at| at >= since), changed, file));
        }
    }
    by_shell.sort();
    out.extend(by_shell.into_iter().map(|(_, _, file)| file));
    out
}

/// The file to show for `raw`, a path a tool call named: only an existing Markdown file inside one of `folders`
/// (the agent's shell's folder, then the one the agent started in), and not inside an agent's own folder under
/// one of `homes`. A relative path is looked for in each folder in turn; `~/` is the first of `homes`.
pub fn keep(raw: &str, folders: &[PathBuf], homes: &[PathBuf]) -> Option<PathBuf> {
    let p = match (raw.strip_prefix("~/"), homes.first()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(raw),
    };
    let ext = p.extension()?.to_str()?.to_ascii_lowercase();
    if ext != "md" && ext != "markdown" {
        return None;
    }
    let roots: Vec<PathBuf> = folders.iter().filter_map(|f| f.canonicalize().ok()).collect();
    let file = folders
        .iter()
        .filter_map(|folder| folder.join(&p).canonicalize().ok())
        .find(|file| file.is_file() && roots.iter().any(|root| file.starts_with(root)))?;
    (!in_agent_dir(&file, homes)).then_some(file)
}

/// Whether `file` is inside an agent's own folder under one of `homes`, such as `~/.claude`.
pub fn in_agent_dir(file: &Path, homes: &[PathBuf]) -> bool {
    homes.iter().any(|h| AGENT_DIRS.iter().any(|d| file.starts_with(h.join(d))))
}

/// `tos hook --agent NAME`: run by an agent after a tool call, with the call as JSON on stdin. Never fails and
/// prints nothing, so it can't get in the agent's way; agy alone expects `{}`.
pub fn hook(agent: Agent) {
    let mut input = String::new();
    let _ = std::io::stdin().read_to_string(&mut input);
    let result = hook_inner(agent, &input);
    if env::var_os("TOS_HOOK_LOG").is_some() {
        log_hook(agent, &input, &result);
    }
    if agent == Agent::Agy {
        let _ = std::io::stdout().write_all(b"{}\n");
    }
}

fn hook_inner(agent: Agent, input: &str) -> anyhow::Result<Vec<PathBuf>> {
    let (Ok(session), Some(pane)) =
        (env::var("TOS_SESSION"), env::var("TOS_PANE_ID").ok().and_then(|p| p.parse().ok()))
    else {
        return Ok(Vec::new());
    };
    let payload: Value = serde_json::from_str(input).context("reading the hook's JSON")?;
    if agent == Agent::Claude && payload["hook_event_name"] == "SessionStart" {
        // Claude Code gives its hooks its process id, by which the server knows the pane's Claude from one that
        // it runs as a command (docs/findings/2026-12-29-claude-session-start-hook.md).
        let pid = env::var("CLAUDE_PID").ok().and_then(|p| p.parse().ok()).context("no CLAUDE_PID")?;
        let text = |key: &str| payload[key].as_str().with_context(|| format!("no {key}"));
        let conversation =
            Conversation { id: text("session_id")?.to_owned(), transcript: text("transcript_path")?.into() };
        let action = CliAction::AgentConversation { pane, pid, conversation };
        client::command(&session, Command::Action(action))?;
        return Ok(Vec::new());
    }
    let cwd = match payload["cwd"].as_str() {
        Some(dir) => PathBuf::from(dir),
        None => env::current_dir()?,
    };
    // Claude Code's `cwd` is its shell's folder, which a `cd` moves for every later call; the folder Claude
    // started in is in CLAUDE_PROJECT_DIR (docs/findings/2026-12-23-claude-bash-hook-payload.md).
    let started = match agent {
        Agent::Claude => env::var_os("CLAUDE_PROJECT_DIR").map(PathBuf::from).filter(|dir| dir.is_absolute()),
        _ => None,
    };
    let mut folders = vec![cwd];
    if let Some(dir) = started.filter(|dir| *dir != folders[0]) {
        folders.push(dir);
    }
    let files = written(&payload, &folders, paths::home_dirs(), began(&payload, SystemTime::now()));
    // The docs pane starts in the folder the agent started in, and names the files from there.
    let folder = folders.last().cloned();
    for file in &files {
        let action = CliAction::AddDoc { pane: Some(pane), path: file.clone(), cwd: folder.clone() };
        client::command(&session, Command::Action(action))?;
    }
    Ok(files)
}

/// With `TOS_HOOK_LOG` set, each call and what came of it goes to `agents/hook.log` in the state folder.
fn log_hook(agent: Agent, input: &str, result: &anyhow::Result<Vec<PathBuf>>) {
    let path = paths::state_dir().join("agents/hook.log");
    let _ = fs::create_dir_all(path.parent().unwrap_or(Path::new("/")));
    let outcome = match result {
        Ok(files) => format!("shown: {files:?}"),
        Err(e) => format!("error: {e:#}"),
    };
    let pane: Option<OsString> = env::var_os("TOS_PANE_ID");
    let line = format!("--- {} pane {:?}\n{}\n{outcome}\n", agent.program(), pane, input.trim());
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(payload: Value) -> Vec<String> {
        named_files(&payload)
    }

    #[test]
    fn each_agents_payload_names_its_file() {
        // Claude Code, Codex, Gemini, Grok: tool_input.file_path.
        let claude =
            json!({"cwd": "/w", "tool_name": "Write", "tool_input": {"file_path": "/w/docs/x.md", "content": "# X\n"}});
        assert_eq!(files(claude), ["/w/docs/x.md"]);
        // agy: camelCase, toolCall.args, with the path's key unknown.
        let agy = json!({"cwd": "/w", "toolCall": {"name": "write_to_file", "args": {"TargetFile": "/w/plan.md", "CodeContent": "x"}}});
        assert_eq!(files(agy), ["/w/plan.md"]);
        // Cursor's afterFileEdit: file_path at the top.
        let cursor = json!({"file_path": "/w/a.md", "edits": [{"old_string": "a", "new_string": "b"}]});
        assert_eq!(files(cursor), ["/w/a.md"]);
        // Kiro, Goose and others: tool_input.path.
        assert_eq!(files(json!({"tool_input": {"path": "n.md"}})), ["n.md"]);
    }

    #[test]
    fn patches_name_their_files() {
        let patch = "*** Begin Patch\n*** Add File: docs/new.md\n+# New\n*** Update File: src/main.rs\n@@\n-a\n+b\n*** End Patch";
        // As apply_patch's own input, and as a shell command's argument list.
        assert_eq!(files(json!({"tool_input": {"input": patch}})), ["docs/new.md", "src/main.rs"]);
        assert_eq!(files(json!({"tool_input": {"command": ["apply_patch", patch]}})), ["docs/new.md", "src/main.rs"]);
        // A plain command names nothing.
        assert!(files(json!({"tool_input": {"command": "cat README.md"}})).is_empty());
    }

    #[test]
    fn only_markdown_inside_the_working_folder_shows() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let work = root.join("work");
        for f in ["work/docs/x.md", "work/notes.MARKDOWN", "work/main.rs", "elsewhere.md", "work/.claude/m.md"] {
            let p = root.join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, "x").unwrap();
        }
        let homes = [root.clone()];
        let folders = [work.clone()];
        assert_eq!(keep("docs/x.md", &folders, &homes), Some(work.join("docs/x.md")));
        assert_eq!(
            keep(&work.join("notes.MARKDOWN").to_string_lossy(), &folders, &homes),
            Some(work.join("notes.MARKDOWN"))
        );
        assert_eq!(keep("main.rs", &folders, &homes), None);
        assert_eq!(keep("../elsewhere.md", &folders, &homes), None);
        assert_eq!(keep("missing.md", &folders, &homes), None);
        // `~/` is the home folder, as the shell would have it.
        assert_eq!(keep("~/work/docs/x.md", &folders, &homes), Some(work.join("docs/x.md")));
        assert_eq!(keep("~/elsewhere.md", &folders, &homes), None);
        // An agent's own folder never shows, even when the agent runs in the folder that holds it.
        assert_eq!(keep(".claude/m.md", &folders, std::slice::from_ref(&work)), None);
        assert_eq!(keep("work/.claude/m.md", std::slice::from_ref(&root), &[]), Some(work.join(".claude/m.md")));
    }

    #[test]
    fn the_folder_the_agent_started_in_counts_when_its_shell_has_moved() {
        // docs/findings/2026-12-23-claude-bash-hook-payload.md: after `cd docs`, Claude's `cwd` is work/docs.
        let dir = tempfile::tempdir().unwrap();
        let work = dir.path().canonicalize().unwrap().join("work");
        fs::create_dir_all(work.join("docs")).unwrap();
        for f in ["README.md", "docs/x.md"] {
            fs::write(work.join(f), "x").unwrap();
        }
        let moved = [work.join("docs")];
        let both = [work.join("docs"), work.clone()];
        // By its full path, as `Write` names it: outside the shell's folder, inside the starting one.
        let readme = work.join("README.md").to_string_lossy().into_owned();
        assert_eq!(keep(&readme, &moved, &[]), None);
        assert_eq!(keep(&readme, &both, &[]), Some(work.join("README.md")));
        // A relative name is looked for in the shell's folder first, then in the starting one.
        assert_eq!(keep("x.md", &both, &[]), Some(work.join("docs/x.md")));
        assert_eq!(keep("../README.md", &both, &[]), Some(work.join("README.md")));
        assert_eq!(keep("README.md", &both, &[]), Some(work.join("README.md")));
        assert_eq!(keep("../../outside.md", &both, &[]), None);
    }

    #[test]
    fn a_shell_commands_words_that_look_like_markdown() {
        // The shape of the command that the docs pane missed (docs/findings/2026-12-23-docs-pane-misses-shell-writes.md).
        let command = "cat > /w/fact-check.md <<'E'\n# A fact check\n\nSee `money-flow.md`, [the plan](docs/plan.md#steps) \
                       and notes.md.\nE\npython3 /tmp/e3.py; cd /w; grep -n -A12 \"Broadcom\" strategy.md; git status --short .";
        assert_eq!(
            markdown_words(command),
            ["/w/fact-check.md", "money-flow.md", "docs/plan.md", "strategy.md"],
            "`notes.md.` ends a sentence, so it isn't a name"
        );
        assert_eq!(
            markdown_words("pandoc a.docx --output=out.md && tee -a \"LOG.MD\" <x.markdown >>~/n.md;mv a.md b.md"),
            ["out.md", "LOG.MD", "x.markdown", "~/n.md", "a.md", "b.md"]
        );
        // Not Markdown, no name before the ending, and each name once.
        assert!(markdown_words("md5sum x.md5 .md a.mdx README").is_empty());
        assert_eq!(markdown_words("cat a.md a.md"), ["a.md"]);
        assert_eq!(markdown_words(&"x.md y.md ".repeat(MAX_WORDS)).len(), 2);
        let many: String = (0..MAX_WORDS + 9).map(|i| format!("f{i}.md ")).collect();
        assert_eq!(markdown_words(&many).len(), MAX_WORDS);
    }

    #[test]
    fn each_agents_payload_gives_its_shell_command() {
        // Claude Code and Gemini: tool_input.command. The description isn't a command.
        let claude =
            json!({"tool_name": "Bash", "tool_input": {"command": "cat > x.md", "description": "Write notes.md"}});
        assert_eq!(command_texts(&claude), ["cat > x.md"]);
        // Codex: a list of arguments, or `cmd`.
        assert_eq!(
            command_texts(&json!({"tool_input": {"command": ["bash", "-lc", "echo > y.md"]}})),
            ["bash", "-lc", "echo > y.md"]
        );
        assert_eq!(command_texts(&json!({"tool_input": {"cmd": "echo > y.md", "workdir": "/w"}})), ["echo > y.md"]);
        // agy: toolCall.args, in either spelling.
        assert_eq!(
            command_texts(&json!({"toolCall": {"args": {"CommandLine": "touch z.md", "Cwd": "/w"}}})),
            ["touch z.md"]
        );
        assert_eq!(command_texts(&json!({"toolCall": {"args": {"command_line": "touch z.md"}}})), ["touch z.md"]);
        // A file tool has none: what it writes isn't read as a command.
        let write = json!({"tool_name": "Write", "tool_input": {"file_path": "/w/a.md", "content": "run `cat b.md`"}});
        assert!(command_texts(&write).is_empty());
    }

    #[test]
    fn a_command_began_its_duration_ago_and_a_little_more() {
        let now = UNIX_EPOCH + Duration::from_secs(1_000_000);
        let ago = |payload: Value| now.duration_since(began(&payload, now)).unwrap();
        // Claude Code says how long the call ran.
        assert_eq!(ago(json!({"duration_ms": 3041})), Duration::from_millis(3041) + HOOK_DELAY);
        assert_eq!(ago(json!({"duration_ms": 0})), HOOK_DELAY);
        // An agent that doesn't, or says nonsense.
        assert_eq!(ago(json!({})), UNTIMED_COMMAND + HOOK_DELAY);
        assert_eq!(ago(json!({"duration_ms": -5})), UNTIMED_COMMAND + HOOK_DELAY);
        assert_eq!(ago(json!({"duration_ms": "soon"})), UNTIMED_COMMAND + HOOK_DELAY);
        // Nonsense the other way is cut short and overflows nothing: every file then counts as changed.
        assert!(began(&json!({"duration_ms": 1e300}), now) < UNIX_EPOCH);
    }

    #[test]
    fn a_shell_command_shows_the_markdown_it_changed_the_new_file_last() {
        let pause = || std::thread::sleep(Duration::from_millis(60));
        let dir = tempfile::tempdir().unwrap();
        let work = dir.path().canonicalize().unwrap().join("work");
        fs::create_dir_all(&work).unwrap();
        // Before the command: the strategy, and a file its text only mentions.
        fs::write(work.join("strategy.md"), "# Strategy\n").unwrap();
        fs::write(work.join("money-flow.md"), "# Money\n").unwrap();
        fs::write(work.join("data.csv"), "a,b\n").unwrap();
        // File times come from a coarser clock than `SystemTime::now`, so leave a gap on each side.
        pause();
        let since = SystemTime::now();
        pause();
        // The command: it creates the fact check, then a script it runs edits the strategy.
        fs::write(work.join("fact-check.md"), "# A fact check\n").unwrap();
        pause();
        fs::write(work.join("strategy.md"), "# Strategy\n\nSee the fact check.\n").unwrap();
        fs::write(work.join("data.csv"), "a,b\n1,2\n").unwrap();
        let command = format!(
            "cat > {}/fact-check.md <<'E'\n# A fact check\nSee `money-flow.md`.\nE\npython3 /tmp/e3.py > data.csv; \
             grep -n Broadcom strategy.md missing.md",
            work.display()
        );
        let bash = json!({"tool_name": "Bash", "tool_input": {"command": command}});
        let folders = [work.clone()];
        // The strategy changed last, but the fact check is new, so it goes last: following ends on it.
        assert_eq!(written(&bash, &folders, &[], since), [work.join("strategy.md"), work.join("fact-check.md")]);
        // A later command that only reads them shows nothing.
        pause();
        let later = SystemTime::now();
        assert!(written(&bash, &folders, &[], later).is_empty());
        // A rename counts as a change, though the content's time stays.
        pause();
        fs::rename(work.join("money-flow.md"), work.join("flow.md")).unwrap();
        let mv = json!({"tool_input": {"command": "mv money-flow.md flow.md && cat strategy.md"}});
        assert_eq!(written(&mv, &folders, &[], later), [work.join("flow.md")]);
        // A file named by path shows whatever its time, first, and once.
        let both =
            json!({"tool_input": {"file_path": work.join("strategy.md"), "command": "touch strategy.md flow.md"}});
        assert_eq!(written(&both, &folders, &[], later), [work.join("strategy.md"), work.join("flow.md")]);
    }

    #[test]
    fn each_agent_gets_its_hook_and_prompt() {
        let dir = Path::new("/s/agents");
        let hook = "/bin/tos hook --agent x";
        let args = vec!["--resume".to_owned()];

        let c = plan(Agent::Claude, args.clone(), Some("Hi"), hook, dir);
        assert_eq!(c.program, "claude");
        assert_eq!(
            c.args,
            ["--settings", "/s/agents/claude/settings.json", "--append-system-prompt", "Hi", "--resume"]
        );
        let settings: Value = serde_json::from_str(&c.files[0].1).unwrap();
        assert_eq!(settings["hooks"]["PostToolUse"][0]["matcher"], "Write|Edit|MultiEdit|Bash");
        assert_eq!(settings["hooks"]["PostToolUse"][0]["hooks"][0]["command"], hook);
        assert_eq!(settings["hooks"]["SessionStart"][0]["hooks"][0]["command"], hook);

        let x = plan(Agent::Codex, args.clone(), Some("say \"hi\"\nok"), hook, dir);
        assert_eq!(x.args[0], "-c");
        assert_eq!(
            x.args[1],
            r#"hooks.PostToolUse=[{hooks=[{type="command",command="/bin/tos hook --agent x",timeout=10}]}]"#
        );
        assert_eq!(x.args[3], r#"developer_instructions="say \"hi\"\nok""#);
        assert_eq!(x.args[4], "--resume");
        assert!(x.files.is_empty());

        let g = plan(Agent::Gemini, args.clone(), Some("Hi"), hook, dir);
        assert_eq!(g.args, ["--resume"], "Gemini has no way to add to its prompt");
        let settings: Value = serde_json::from_str(&g.files[0].1).unwrap();
        assert_eq!(settings["hooks"]["AfterTool"][0]["matcher"], "write_file|replace|run_shell_command");
        assert_eq!(
            g.env,
            [("GEMINI_CLI_SYSTEM_SETTINGS_PATH".to_owned(), "/s/agents/gemini/settings.json".to_owned())]
        );

        let k = plan(Agent::Cursor, args.clone(), None, hook, dir);
        assert_eq!(
            (k.program.as_str(), &k.args[..2]),
            ("agent", &["--plugin-dir".to_owned(), "/s/agents/cursor-plugin".to_owned()][..])
        );
        assert_eq!(k.files.len(), 2);

        let r = plan(Agent::Grok, args.clone(), None, hook, dir);
        assert_eq!(r.args, ["--plugin-dir", "/s/agents/grok-plugin", "--resume"]);

        let a = plan(Agent::Agy, args, Some("Hi"), hook, dir);
        assert_eq!(a.args, ["--settings", "/s/agents/agy/settings.json", "--resume"]);
        let settings: Value = serde_json::from_str(&a.files[0].1).unwrap();
        assert_eq!(settings["hooks"]["tos-docs"]["PostToolUse"][0]["hooks"][0]["command"], hook);
    }

    #[test]
    fn a_claude_in_the_issue_queue_also_tells_tos_chief() {
        let dir = Path::new("/s/agents");
        let mut launch = plan(Agent::Claude, vec!["hi".to_owned()], None, "docs", dir);
        watch_queue(&mut launch, "/bin/tos chief hook queue", dir);
        let (path, text) = &launch.files[0];
        assert_eq!(path, Path::new("/s/agents/claude/settings-issues.json"));
        assert_eq!(launch.args, ["--settings", "/s/agents/claude/settings-issues.json", "hi"]);
        assert!(include_str!("../chief/chief.py").contains("WRITER_SETTINGS = \"claude/settings-issues.json\""));
        let settings: Value = serde_json::from_str(text).unwrap();
        for event in ["SessionStart", "UserPromptSubmit", "Stop", "PostToolUse"] {
            assert!(settings["hooks"][event].to_string().contains("/bin/tos chief hook queue"), "{event}");
        }
        // The docs pane's hook stays.
        for event in ["SessionStart", "PostToolUse"] {
            assert_eq!(settings["hooks"][event][0]["hooks"][0]["command"], "docs", "{event}");
        }
    }

    #[test]
    fn the_issue_queues_folder_is_read_from_chiefs_settings() {
        let dir = |text: &str| issues_dir(text, Path::new("/home/me"));
        assert_eq!(dir("GH_USER=me\nISSUES_DIR=~/tos-issues\n"), Some("/home/me/tos-issues".into()));
        assert_eq!(dir("ISSUES_DIR=/old\n ISSUES_DIR = \"/q/my issues\" \n"), Some("/q/my issues".into()));
        assert_eq!(dir("ISSUES_DIR=\n"), None);
        assert_eq!(dir("# ISSUES_DIR=/q\n"), None);
    }

    #[test]
    fn a_claude_that_tos_started_is_typed_back_as_tos_claude() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let settings = Path::new("/s/agents/claude/settings.json");
        let launched = |a: &[&str], prompted| launched_args(&args(a), settings, prompted).map(<[String]>::to_vec);
        let ours = "/s/agents/claude/settings.json";
        assert_eq!(
            launched(&["claude", "--settings", ours, "--append-system-prompt", "Hi", "--model", "opus"], true),
            Some(args(&["--model", "opus"]))
        );
        assert_eq!(launched(&["node", "/bin/claude", "--settings", ours], true), Some(Vec::new()));
        // With an empty agent-prompt.md tos adds none, so this one is the user's.
        assert_eq!(
            launched(&["claude", "--settings", ours, "--append-system-prompt", "Hi"], false),
            Some(args(&["--append-system-prompt", "Hi"]))
        );
        // Started without tos.
        assert_eq!(launched(&["claude"], true), None);
        assert_eq!(launched(&["claude", "--settings", "/mine.json"], true), None);
        assert_eq!(launched(&["claude", "--settings"], true), None);
        assert_eq!(launched(&[], true), None);
    }

    #[test]
    fn a_resumed_claude_keeps_its_options_and_not_its_prompt() {
        let lasting = |a: &[&str]| lasting_args(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(lasting(&["--model", "opus", "plan the export"]), ["--model", "opus"]);
        assert_eq!(lasting(&["plan the export", "--verbose"]), ["--verbose"]);
        assert_eq!(
            lasting(&["--add-dir", "/a", "/b", "--effort=low", "go"]),
            ["--add-dir", "/a", "/b", "--effort=low"]
        );
        // A value may look like an option, or like nothing at all.
        assert_eq!(lasting(&["--append-system-prompt", "- be brief", "go"]), ["--append-system-prompt", "- be brief"]);
        assert_eq!(lasting(&["--debug", "--model", "opus"]), ["--debug", "--model", "opus"]);
        // What chose the conversation it started with, or made its worktree.
        assert!(lasting(&["--resume", "7c1e"]).is_empty());
        assert!(lasting(&["--resume=7c1e", "-c", "--session-id", "91ab", "--fork-session", "-w", "foo"]).is_empty());
        assert_eq!(lasting(&["--verbose", "--", "--model", "is a word of the prompt"]), ["--verbose"]);
        // An option newer than the list: its word may be a prompt.
        assert_eq!(lasting(&["--new-flag", "word", "--model", "opus"]), ["--new-flag", "--model", "opus"]);
    }

    #[test]
    fn a_conversation_can_be_resumed_when_its_transcript_exists() {
        let dir = tempfile::tempdir().unwrap();
        let (project, worktree) = (dir.path().join("-w"), dir.path().join("-w--claude-worktrees-foo"));
        fs::create_dir_all(&project).unwrap();
        fs::create_dir_all(&worktree).unwrap();
        let talk = |id: &str| Conversation { id: id.into(), transcript: project.join(format!("{id}.jsonl")) };
        assert_eq!(resumable(&talk("7c1e")), None, "nothing was said");
        fs::write(project.join("7c1e.jsonl"), "{}\n").unwrap();
        assert_eq!(resumable(&talk("7c1e")), Some("7c1e"));
        fs::write(worktree.join("91ab.jsonl"), "{}\n").unwrap();
        assert_eq!(resumable(&talk("91ab")), Some("91ab"), "moved to another project's folder");
        fs::write(project.join("--bg.jsonl"), "{}\n").unwrap();
        assert_eq!(resumable(&talk("--bg")), None, "an option isn't an id");
    }

    #[test]
    fn quoting() {
        assert_eq!(sh_quote("/home/me/.local/bin/tos"), "/home/me/.local/bin/tos");
        assert_eq!(sh_quote("/My Apps/tos"), "'/My Apps/tos'");
        assert_eq!(sh_quote("it's"), r"'it'\''s'");
        assert_eq!(toml_string("a\\b\t"), r#""a\\b\t""#);
    }
}
