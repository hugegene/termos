//! `tos`, the command of termos: a terminal workspace with persistent sessions, tabs, split panes and a
//! built-in file finder.

mod agents;
mod chief;
mod cli;
mod client;
#[cfg(test)]
mod docs;
mod docsview;
mod kdl;
mod keyspec;
mod logger;
mod os;
mod paths;
mod protocol;
mod server;
mod update;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::bail;
use clap::{Args, Parser, Subcommand};

use protocol::Command;

#[derive(Parser)]
// The extension API's version is in `--version`. Within a version, commands, flags, JSON fields and events
// are only ever added, never renamed, removed or changed in meaning (docs/cli.md).
#[command(
    name = "tos",
    version = concat!(env!("CARGO_PKG_VERSION"), " (extension API 2)"),
    about = "termos, a terminal workspace: persistent sessions, tabs, split panes and a file finder"
)]
struct Cli {
    /// Session name (default: the session you're in, else "main")
    #[arg(short, long)]
    session: Option<String>,
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

/// `-s NAME` on each command that works on one session. It's given before any further subcommand
/// (`tos action -s work new-tab`), because zellij's actions use `-s` for their own flags.
#[derive(Args, Default)]
struct SessionOpt {
    /// Session name (default: the session you're in, else "main")
    #[arg(short, long)]
    session: Option<String>,
}

/// zellij's `attach`, with its flags.
#[derive(Args, Default)]
struct AttachArgs {
    /// Session name (default: the session you're in, else "main")
    name: Option<String>,
    #[command(flatten)]
    s: SessionOpt,
    /// Create the session if it doesn't exist (always the case in tos; accepted for zellij's habit)
    #[arg(short, long)]
    #[allow(dead_code)]
    create: bool,
    /// Start the session in the background without attaching
    #[arg(short = 'b', long)]
    create_background: bool,
    /// Forget the saved layout first, so the session starts fresh
    #[arg(long)]
    forget: bool,
    /// When restoring, run the commands that were running instead of waiting for Enter
    #[arg(short, long)]
    force_run_commands: bool,
}

#[derive(Subcommand)]
enum Cmd {
    /// Attach to a session, starting it if needed (the default)
    #[command(visible_alias = "a")]
    #[command(
        after_long_help = "Examples:\n  tos attach work            # attach to \"work\", starting it if needed\n  tos attach -b work         # start it in the background, without attaching\n  tos attach --forget work   # start fresh, without the saved layout"
    )]
    Attach(AttachArgs),
    /// Start a session without attaching (same as `attach -b`)
    Start {
        name: Option<String>,
        #[command(flatten)]
        s: SessionOpt,
    },
    /// List sessions, including exited ones that attaching restores
    #[command(visible_alias = "list-sessions")]
    Ls {
        /// Print just the session names
        #[arg(short, long)]
        short: bool,
        /// List in reverse order
        #[arg(short, long)]
        reverse: bool,
        /// No colours or formatting (tos prints none; accepted for zellij's habit)
        #[arg(short, long)]
        #[allow(dead_code)]
        no_formatting: bool,
    },
    /// End a session and every program in it (attach again to restore its layout)
    #[command(visible_aliases = ["kill-session", "k"])]
    Kill {
        name: Option<String>,
        #[command(flatten)]
        s: SessionOpt,
    },
    /// End every running session (attach again to restore their layouts)
    #[command(visible_aliases = ["kill-all-sessions", "ka"])]
    KillAll {
        /// Don't ask first
        #[arg(short, long)]
        yes: bool,
    },
    /// End a session and start it again, restoring its layout: moves it to a newly installed tos
    #[command(
        after_long_help = "Examples:\n  tos restart                # the session you're in, after `tos update`\n  tos restart -y --all       # every running session, without asking\n  tos restart -f work        # \"work\", running its commands again\n\nA session keeps running the tos that started it. `tos restart` ends it, as `tos kill` does, and starts it again from the tos you typed. Each terminal attached to the session comes back to it by itself, as that tos too: no detach, and nothing to type in the outer shell. The programs in its panes end; their tabs, panes, folders and commands are restored, as `tos attach` restores them. Where `tos claude` was running, its conversation opens again by itself, and the poller of `tos chief` starts again. Any other command is typed at the prompt and waits for Enter, unless you restart with -f.\n\nA terminal attached with a tos older than 0.4.23 doesn't come back by itself: it shows \"[session NAME ended]\", and `tos attach NAME` there attaches to the restarted session."
    )]
    Restart {
        /// Session name (default: the session you're in, else "main")
        name: Option<String>,
        #[command(flatten)]
        s: SessionOpt,
        /// Every running session
        #[arg(short, long, conflicts_with_all = ["name", "session"])]
        all: bool,
        /// Run the commands that were running instead of typing them and waiting for Enter
        #[arg(short, long)]
        force_run_commands: bool,
        /// Don't ask first
        #[arg(short, long)]
        yes: bool,
    },
    /// Forget a saved session so it isn't restored (default: the current session name)
    #[command(visible_aliases = ["delete-session", "d"])]
    Delete {
        name: Option<String>,
        #[command(flatten)]
        s: SessionOpt,
        /// Also end it if it's running
        #[arg(short, long)]
        force: bool,
    },
    /// Forget every exited session
    #[command(visible_aliases = ["delete-all-sessions", "da"])]
    DeleteAll {
        /// Don't ask first
        #[arg(short, long)]
        yes: bool,
        /// Also end and forget the running sessions
        #[arg(short, long)]
        force: bool,
    },
    /// Open a finder tab on DIR (default: the current folder)
    Finder {
        dir: Option<PathBuf>,
        #[command(flatten)]
        s: SessionOpt,
    },
    /// Change the session from scripts: zellij's actions (same names and flags) and termos's own
    #[command(visible_alias = "ac")]
    Action {
        #[command(flatten)]
        s: SessionOpt,
        #[command(subcommand)]
        action: cli::ActionCmd,
    },
    /// Run COMMAND in a new pane (zellij's `run`); prints the pane's id. The session comes from `tos -s`
    #[command(visible_alias = "r")]
    #[command(
        after_long_help = "Examples:\n  tos run -- htop\n  tos run -d right -n logs -- tail -f app.log\n  tos -s work run -s -- make deploy   # typed at a prompt, not run"
    )]
    Run(cli::PaneArgs),
    /// Open FILE in the editor in a new pane (zellij's `edit`); prints the pane's id
    #[command(visible_alias = "e")]
    Edit(cli::EditArgs),
    /// Print events as JSON lines until the session ends: tabs and panes opening, closing, renaming and
    /// gaining focus, mode changes, clients. With -p, also those panes' text whenever it changes. The
    /// session comes from `tos -s`
    #[command(
        after_long_help = "Examples:\n  tos subscribe -f json                 # every event as a JSON line\n  tos subscribe -p terminal_3           # pane 3's text whenever it changes\n  tos subscribe -p 3 -s 100 --ansi      # first with 100 lines of scrollback, in colour"
    )]
    Subscribe {
        /// Panes whose text to print when it changes (e.g. terminal_1 or 1)
        #[arg(short, long = "pane-id", num_args = 1.., value_parser = cli::pane_id)]
        pane_id: Vec<protocol::PaneId>,
        /// raw: pane text as plain lines; json: every event as a JSON line
        #[arg(short, long, value_enum, default_value = "raw")]
        format: SubscribeFormat,
        /// Include the scrollback in the first delivery: all of it, or the last N lines
        #[arg(short, long, num_args = 0..=1, default_missing_value = "all")]
        scrollback: Option<String>,
        /// Keep colours and styles in pane text
        #[arg(long)]
        ansi: bool,
    },
    /// Show a running session read-only (zellij's `watch`); q or Ctrl+C stops watching
    #[command(visible_alias = "w")]
    Watch {
        /// Session name (default: the session you're in, else "main")
        name: Option<String>,
    },
    /// List the session's panes
    ListPanes {
        #[command(flatten)]
        s: SessionOpt,
        /// Print JSON
        #[arg(short, long)]
        json: bool,
        /// Every column
        #[arg(short, long)]
        all: bool,
    },
    /// Print a pane's text (default: the focused pane)
    DumpScreen {
        #[command(flatten)]
        s: SessionOpt,
        #[command(flatten)]
        a: cli::DumpScreenArgs,
    },
    /// Install the newest release over this one (only a tos installed by the one-line installer)
    #[command(
        after_long_help = "Examples:\n  tos update                    # the newest release; nothing if this is it\n  tos update --version 0.3.0    # a particular one, for example to go back\n\nThe installer keeps the version before, so a session still running it is unaffected. Afterwards, tos update names the sessions still running and how to move them to the new version: `tos restart` in a pane of a session, or `tos restart --all`. It ends the session and brings it back in the same terminal, with its tabs and panes restored."
    )]
    Update {
        /// The release to install, such as 0.3.0 (default: the newest)
        #[arg(long)]
        version: Option<String>,
        /// Install a --version from before `tos update` existed (0.2.x), after which only the one-line
        /// installer can bring you forward
        #[arg(long, requires = "version")]
        force: bool,
    },
    /// Start Claude Code with the docs pane's hook: the .md files it writes in its folder show beside it
    #[command(disable_help_flag = true, after_long_help = AGENT_HELP)]
    Claude(AgentArgs),
    /// Start OpenAI's Codex CLI with the docs pane's hook (Codex asks once to trust it)
    #[command(disable_help_flag = true, after_long_help = AGENT_HELP)]
    Codex(AgentArgs),
    /// Start Google's Antigravity CLI (agy) with the docs pane's hook
    #[command(disable_help_flag = true, after_long_help = AGENT_HELP)]
    Agy(AgentArgs),
    /// Start Cursor's CLI (agent) with the docs pane's hook
    #[command(disable_help_flag = true, after_long_help = AGENT_HELP)]
    Agent(AgentArgs),
    /// Start xAI's Grok Build (grok) with the docs pane's hook
    #[command(disable_help_flag = true, after_long_help = AGENT_HELP)]
    Grok(AgentArgs),
    /// Start Google's Gemini CLI with the docs pane's hook
    #[command(disable_help_flag = true, after_long_help = AGENT_HELP)]
    Gemini(AgentArgs),
    /// Hand work to Claude tabs: its poller opens one for each pull request that needs you, and for each issue in
    /// your queue of tasks, one at a time in each repository (it was prbot). A Python script inside tos; needs
    /// Python 3.9 or newer
    #[command(disable_help_flag = true, after_long_help = CHIEF_HELP)]
    Chief(ChiefArgs),
    /// What an agent's hook runs after a tool call, with the call as JSON on stdin: shows the .md files it wrote
    /// in the docs pane. Prints nothing and never fails
    Hook {
        /// The agent whose JSON this is
        #[arg(long, value_enum)]
        agent: agents::Agent,
    },
    /// The docs pane's program: follows a list of files and shows them as an accordion
    #[command(hide = true)]
    Docs {
        #[arg(long)]
        list: PathBuf,
    },
    /// What `tos restart` runs for the session it is typed in: it outlives the pane.
    #[command(name = "__restart", hide = true)]
    RestartHelper {
        name: String,
        #[arg(long)]
        run_commands: bool,
    },
    #[command(name = "__server", hide = true)]
    Server {
        name: String,
        #[arg(long)]
        run_commands: bool,
    },
}

/// An agent launcher's arguments: all of them go to the agent, `--help` included.
#[derive(Args)]
struct AgentArgs {
    /// Arguments for the agent, passed on as they are
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    args: Vec<String>,
}

/// `tos chief`'s arguments: all of them go to its script, `--help` included.
#[derive(Args)]
struct ChiefArgs {
    /// One of its commands and that command's arguments, passed on as they are
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    args: Vec<String>,
}

/// `tos chief`'s examples. The guide is docs/chief.md.
const CHIEF_HELP: &str = "Examples:\n  tos chief init                 # write ~/.config/termos/chief.env; then set REPO_DIRS in it\n  tos chief check                # what's installed and set up, and a test notification\n  tos chief start                # the poller, in a tab of the session you're in\n  tos chief ls                   # the tabs it opened, and what's waiting\n  tos chief new-job review 487   # open a tab by hand\n  tos chief --help               # every command; the guide is docs/chief.md in the repository";

/// The launchers' examples. What they add to the agent is in docs/cli.md ("Agents and the docs pane").
const AGENT_HELP: &str = "Examples:\n  tos claude                    # Claude Code, with the docs pane's hook\n  tos claude --resume           # every argument goes to the agent\n  tos codex \"plan the export\"   # Codex, starting with that prompt\n  tos claude --help             # Claude's own help";

#[derive(Clone, Copy, clap::ValueEnum)]
enum SubscribeFormat {
    Raw,
    Json,
}

/// The session a command works on: a name given after the command, then `-s` after the command, then `-s`
/// before it, then the session you're in, else "main".
fn pick_session(given: [Option<String>; 3], inside: Option<String>) -> anyhow::Result<String> {
    let name = given.into_iter().flatten().next().or(inside).unwrap_or_else(|| "main".into());
    if !paths::valid_session_name(&name) {
        bail!("session names may use letters, digits, '-', '_' and '.' (got '{name}')");
    }
    Ok(name)
}

fn absolute(p: PathBuf) -> anyhow::Result<PathBuf> {
    Ok(if p.is_absolute() { p } else { std::env::current_dir()?.join(p) })
}

fn run(cli: Cli) -> anyhow::Result<()> {
    for note in paths::migrate_from_tb() {
        eprintln!("tos: {note}");
    }
    let Cli { session: top, cmd } = cli;
    let session = |name: Option<String>, s: SessionOpt| {
        pick_session([name, s.session, top.clone()], std::env::var("TOS_SESSION").ok())
    };
    match cmd.unwrap_or(Cmd::Attach(AttachArgs::default())) {
        Cmd::Server { name, run_commands } => {
            // The server's stderr goes nowhere, so failures also go to its log.
            let result = server::run(&name, run_commands);
            if let Err(e) = &result {
                log::error!("{e:#}");
            }
            return result;
        }
        Cmd::Attach(a) => {
            let session = session(a.name, a.s)?;
            if !a.create_background {
                client::ensure_outside()?;
            }
            if a.forget {
                client::forget_saved(&session)?;
            }
            if a.create_background {
                start(&session, a.force_run_commands)?;
            } else {
                client::attach(&session, a.force_run_commands)?;
            }
        }
        Cmd::Start { name, s } => start(&session(name, s)?, false)?,
        Cmd::Ls { short, reverse, .. } => client::list_sessions(short, reverse)?,
        Cmd::Kill { name, s } => client::kill_session(&session(name, s)?, false)?,
        Cmd::KillAll { yes } => client::kill_all_sessions(yes)?,
        Cmd::Restart { name, s, all, force_run_commands, yes } => {
            let names = if all { client::running_sessions() } else { vec![session(name, s)?] };
            client::restart_sessions(&names, force_run_commands, yes)?
        }
        Cmd::RestartHelper { name, run_commands } => client::restart_session(&name, run_commands)?,
        Cmd::Delete { name, s, force } => client::delete_session(&session(name, s)?, force)?,
        Cmd::DeleteAll { yes, force } => client::delete_all_sessions(yes, force)?,
        Cmd::Finder { dir, s } => {
            let session = session(None, s)?;
            let dir = absolute(dir.unwrap_or(std::env::current_dir()?))?;
            let inside = std::env::var("TOS_SESSION").is_ok_and(|s| s == session);
            client::ensure_server(&session, false)?;
            client::command(&session, Command::Finder { dir: Some(dir) })?;
            if !inside {
                client::attach(&session, false)?;
            }
        }
        Cmd::Action { s, action } => cli::run(&session(None, s)?, action)?,
        Cmd::Run(a) => cli::send_plain(&session(None, SessionOpt::default())?, cli::new_pane(a)?)?,
        Cmd::Edit(a) => cli::send_plain(&session(None, SessionOpt::default())?, cli::edit(a)?)?,
        Cmd::ListPanes { s, json, all } => {
            cli::list_panes(&session(None, s)?, cli::ListPanesArgs { json, all, ..Default::default() })?
        }
        Cmd::DumpScreen { s, a } => cli::dump_screen(&session(None, s)?, a)?,
        Cmd::Watch { name } => client::watch(&session(name, SessionOpt::default())?)?,
        Cmd::Update { version, force } => update::run(version, force)?,
        Cmd::Claude(a) => agents::launch(agents::Agent::Claude, a.args)?,
        Cmd::Codex(a) => agents::launch(agents::Agent::Codex, a.args)?,
        Cmd::Agy(a) => agents::launch(agents::Agent::Agy, a.args)?,
        Cmd::Agent(a) => agents::launch(agents::Agent::Cursor, a.args)?,
        Cmd::Grok(a) => agents::launch(agents::Agent::Grok, a.args)?,
        Cmd::Gemini(a) => agents::launch(agents::Agent::Gemini, a.args)?,
        Cmd::Chief(a) => chief::run(a.args)?,
        Cmd::Hook { agent } => agents::hook(agent),
        Cmd::Docs { list } => docsview::run(list)?,
        Cmd::Subscribe { pane_id, format, scrollback, ansi } => {
            let scrollback = match scrollback.as_deref() {
                None => None,
                Some("all") => Some(None),
                Some(n) => Some(Some(n.parse().map_err(|_| anyhow::anyhow!("--scrollback takes a number of lines"))?)),
            };
            let json = matches!(format, SubscribeFormat::Json);
            client::subscribe(&session(None, SessionOpt::default())?, pane_id, scrollback, ansi, json)?
        }
    }
    Ok(())
}

/// Starts a session without attaching.
fn start(session: &str, run_commands: bool) -> anyhow::Result<()> {
    client::ensure_server(session, run_commands)?;
    // A restored session already has tabs.
    client::command(session, Command::EnsureTab)?;
    Ok(())
}

fn main() -> ExitCode {
    paths::remember_program();
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tos: {e:#}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(std::iter::once("tos").chain(args.iter().copied())).unwrap()
    }

    #[test]
    fn the_command_line_is_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn zellij_session_commands_parse() {
        let attach = |args: &[&str]| match parse(args).cmd {
            Some(Cmd::Attach(a)) => a,
            _ => panic!("{args:?} isn't attach"),
        };
        assert_eq!(attach(&["attach", "work"]).name.as_deref(), Some("work"));
        assert_eq!(attach(&["a", "-c", "work"]).name.as_deref(), Some("work"));
        assert_eq!(attach(&["attach", "-s", "work"]).s.session.as_deref(), Some("work"));
        let a = attach(&["attach", "-b", "--forget", "-f", "work"]);
        assert!(a.create_background && a.forget && a.force_run_commands);
        assert!(matches!(parse(&["ls", "-s", "-r", "-n"]).cmd, Some(Cmd::Ls { short: true, reverse: true, .. })));
        let cli = parse(&["-s", "x", "list-sessions", "-s"]);
        assert_eq!(cli.session.as_deref(), Some("x"));
        assert!(matches!(cli.cmd, Some(Cmd::Ls { short: true, .. })));
        assert!(matches!(parse(&["k", "work"]).cmd, Some(Cmd::Kill { name: Some(n), .. }) if n == "work"));
        assert!(matches!(parse(&["kill-session", "work"]).cmd, Some(Cmd::Kill { name: Some(n), .. }) if n == "work"));
        assert!(matches!(parse(&["d", "-f", "work"]).cmd, Some(Cmd::Delete { force: true, .. })));
        assert!(matches!(parse(&["ka", "-y"]).cmd, Some(Cmd::KillAll { yes: true })));
        assert!(matches!(parse(&["da", "-y", "-f"]).cmd, Some(Cmd::DeleteAll { yes: true, force: true })));
        assert!(matches!(parse(&["kill-all-sessions"]).cmd, Some(Cmd::KillAll { yes: false })));
        assert!(matches!(parse(&["delete-all-sessions"]).cmd, Some(Cmd::DeleteAll { .. })));
        // `-s` names the session before `action`'s own subcommand (after it, zellij's flags use `-s`).
        for args in [&["ac", "-s", "w", "go-to-tab", "2"][..], &["-s", "w", "action", "go-to-tab", "2"]] {
            let cli = parse(args);
            match cli.cmd {
                Some(Cmd::Action { s, .. }) => assert_eq!(s.session.or(cli.session).as_deref(), Some("w"), "{args:?}"),
                _ => panic!("{args:?} isn't action"),
            }
        }
    }

    /// docs/cli/ has a page per command, generated from these definitions. `TOS_UPDATE_DOCS=1` rewrites it.
    #[test]
    fn cli_docs_are_current() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/cli");
        let pages = crate::docs::render(Cli::command());
        let on_disk = |d: &std::path::Path| -> Vec<String> {
            let mut found = Vec::new();
            for sub in ["", "action"] {
                if let Ok(entries) = std::fs::read_dir(d.join(sub)) {
                    for e in entries.flatten() {
                        let name = e.file_name().to_string_lossy().into_owned();
                        if name.ends_with(".md") {
                            found.push(if sub.is_empty() { name } else { format!("{sub}/{name}") });
                        }
                    }
                }
            }
            found
        };
        if std::env::var_os("TOS_UPDATE_DOCS").is_some() {
            for old in on_disk(&dir) {
                if !pages.iter().any(|(p, _)| *p == old) {
                    std::fs::remove_file(dir.join(&old)).unwrap();
                }
            }
            for (path, text) in &pages {
                let file = dir.join(path);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, text).unwrap();
            }
            return;
        }
        let mut stale: Vec<String> = pages
            .iter()
            .filter(|(path, text)| std::fs::read_to_string(dir.join(path)).ok().as_deref() != Some(text.as_str()))
            .map(|(path, _)| path.clone())
            .collect();
        stale.extend(on_disk(&dir).into_iter().filter(|f| !pages.iter().any(|(p, _)| p == f)));
        assert!(
            stale.is_empty(),
            "docs/cli is out of date ({}); run: TOS_UPDATE_DOCS=1 cargo test -p tos --bin tos cli_docs",
            stale.join(", ")
        );
    }

    /// docs/cli.md is the extension API's reference: every action must be in it.
    #[test]
    fn every_action_is_documented() {
        let doc = include_str!("../../../docs/cli.md");
        let cmd = Cli::command();
        let action = cmd.find_subcommand("action").expect("an action command");
        for sub in action.get_subcommands().filter(|s| s.get_name() != "help") {
            let name = sub.get_name();
            assert!(doc.contains(&format!("`{name}")), "docs/cli.md doesn't mention `{name}`");
        }
        for top in ["run", "edit", "watch", "subscribe"] {
            assert!(doc.contains(&format!("`tos {top}")), "docs/cli.md doesn't mention `tos {top}`");
        }
    }

    #[test]
    fn the_session_is_picked_in_order() {
        let some = |s: &str| Some(s.to_owned());
        assert_eq!(pick_session([some("a"), some("b"), some("c")], some("d")).unwrap(), "a");
        assert_eq!(pick_session([None, some("b"), some("c")], some("d")).unwrap(), "b");
        assert_eq!(pick_session([None, None, some("c")], some("d")).unwrap(), "c");
        assert_eq!(pick_session([None, None, None], some("d")).unwrap(), "d");
        assert_eq!(pick_session([None, None, None], None).unwrap(), "main");
        assert!(pick_session([some("../x"), None, None], None).is_err());
    }
}
