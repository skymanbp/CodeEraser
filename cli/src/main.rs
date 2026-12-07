//! ce — CodeEraser CLI frontend: dispatch only. The clap surface
//! lives in main_cli.rs (split at the 300-line dogfood gate when the
//! bilingual help landed, M8-G3b); subcommand bodies in main_cmds.rs
//! (the RG13 plan). The full subcommand roster is main_cli.rs's —
//! a milestone list here went stale nine subcommands deep.

mod main_cli;
mod main_cmds;
mod main_erase;
mod main_judge;
mod main_lang;
mod main_merge;
mod main_prelude;
mod main_query;
mod main_score;
mod main_setup;
mod main_similar;
mod main_update;

use codeeraser::daemon;
use main_cli::{Cli, Cmd};
use main_cmds::{self as cmds, json};
use std::process::ExitCode;

fn main() -> ExitCode {
    // pin the language BEFORE clap builds the Command (the help text
    // switches too); the parsed field re-pins the same value, which
    // keeps the flag a real consumer of the declared arg
    codeeraser::i18n::init(main_lang::lang_from_argv().as_deref());
    let cli = parse_localized();
    codeeraser::i18n::init(cli.lang.as_deref());
    // this process is a console face — the only one that arms
    // progress, which is how the MCP, GUI and daemon consumers of the
    // same library stay silent without opting out (plan v2.16). After
    // the language pin, because the phase words switch with it. `ce
    // mcp` and `ce daemon` are this binary but no console: armed, the
    // project's `[ui] lang` pinned their machine faces and a forced
    // `CE_PROGRESS=1` painted over a protocol's stderr (v2.35 G9, R3-36)
    if !matches!(cli.cmd, Cmd::Mcp { .. } | Cmd::Daemon { .. }) {
        codeeraser::progress::arm();
    }
    // which core is a process-level question since every command
    // reads the core's definition package (plan v2.32 step 2):
    // named once, before any command runs
    codeeraser::tables::core(&cli.core);
    let code = match analysis(cli.cmd, &cli.core) {
        Ok(code) => code,
        Err(cmd) => infra(*cmd, &cli.core),
    };
    // the command's one core session ends with it (corelink, Z1)
    codeeraser::corelink::release();
    code
}

/// Parse through the (possibly localized) Command: zh swaps the help
/// strings off main_lang's tables; en is the derive's own untouched
/// surface, so the default help stays byte-identical by construction.
fn parse_localized() -> Cli {
    use clap::{CommandFactory, FromArgMatches};
    let mut cmd = Cli::command();
    if codeeraser::i18n::zh() {
        cmd = main_lang::localize(cmd);
    }
    let matches = match cmd.clone().try_get_matches() {
        Ok(m) => m,
        // A bare `ce` is a question, not a mistake (v0.7.3): the old
        // stderr + exit-2 usage error rendered as a red PowerShell
        // NativeCommandError wall. Overview help on stdout, exit 0;
        // real usage errors keep clap's own loud exit.
        //
        // BOTH kinds mean "no subcommand was named". clap raises
        // DisplayHelpOnMissingArgumentOrSubcommand only when argv is
        // EMPTY (arg_required_else_help), so the moment the documented
        // `--lang zh` selector rode along, the identical question came
        // back as MissingSubcommand and fell to the exit-2 arm: the zh
        // reader was the one user the v0.7.3 fix never reached, and
        // CE_LANG=zh (argv still empty) exited 0 for the same question
        // — two selectors the charter calls equivalent, disagreeing.
        // A typo is InvalidSubcommand, a third kind, and stays loud.
        Err(e)
            if matches!(
                e.kind(),
                clap::error::ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
                    | clap::error::ErrorKind::MissingSubcommand
            ) =>
        {
            let _ = cmd.print_help();
            std::process::exit(0);
        }
        Err(e) => usage_exit(e),
    };
    Cli::from_arg_matches(&matches).unwrap_or_else(|e| usage_exit(e))
}

/// Clap's usage exit 2 is also the PreToolUse deny code — the hook
/// lane (R3 fail-open) prints and exits 1: loud, never blocking.
fn usage_exit(e: clap::Error) -> ! {
    if std::env::args().any(|a| a == "--hook") {
        let _ = e.print();
        std::process::exit(1);
    }
    e.exit()
}

/// Analysis-family dispatch (the metric/judgment subcommands); hands
/// back any command it does not own — boxed, because the handoff is
/// the Err lane and Cmd's largest variant crossed clippy's 128-byte
/// line (ADR-008 P2); one allocation on a once-per-process parse
/// path. `core` is the process's global `--core`. The two-stage match
/// keeps each dispatcher under the repo's own complexity gate as
/// families grow.
fn analysis(cmd: Cmd, core: &str) -> Result<ExitCode, Box<Cmd>> {
    Ok(match cmd {
        Cmd::Scan { path, format } => cmds::scan_cmd(path, format, core),
        Cmd::Churn { root, days, format } => {
            cmds::churn_cmd(&cmds::or_cwd(root), days, json(format), core)
        }
        Cmd::Graph {
            root,
            sites,
            mentions,
            db,
            format,
        } => cmds::graph_cmd(
            &cmds::or_cwd(root),
            (sites, mentions),
            db,
            core,
            json(format),
        ),
        Cmd::Deadcode {
            root,
            db,
            format,
            check,
        } => cmds::deadcode_cmd(&cmds::or_cwd(root), db, core, json(format), check),
        Cmd::Clone(a) => main_judge::clone_cmd(a, core),
        Cmd::Docdup(a) => main_judge::docdup_cmd(a, core),
        Cmd::Join(a) => main_judge::join_cmd(a, core),
        Cmd::Structure(a) => main_judge::structure_cmd(a, core),
        Cmd::Trend(a) => main_judge::trend_cmd(a, core),
        Cmd::Similar(a) => main_similar::similar_cmd(a, core),
        Cmd::Query(a) => main_query::query_cmd(a, core),
        Cmd::Rules(a) => main_query::rules_cmd(a, core),
        Cmd::Flow(a) => main_judge::flow_cmd(a, core),
        Cmd::Merge(a) => main_merge::merge_cmd(a, core),
        Cmd::Arch(a) => main_judge::arch_cmd(a, core),
        Cmd::Erase(a) => main_erase::erase_cmd(a, core),
        Cmd::Check(a) => main_score::check_cmd(a, core),
        Cmd::Baseline(a) => main_score::baseline_cmd(a, core),
        Cmd::Dedup(a) => cmds::dedup_cmd(a, core),
        other => return Err(Box::new(other)),
    })
}

/// Infrastructure dispatch: health, daemon, hooks, servers.
fn infra(cmd: Cmd, core: &str) -> ExitCode {
    match cmd {
        Cmd::Doctor { format, root } => {
            codeeraser::tables::transient(); // a diagnostic creates no state
            cmds::doctor(core, &cmds::or_cwd(root), json(format))
        }
        h @ (Cmd::Probe(_) | Cmd::Settle(_) | Cmd::Prompt(_) | Cmd::Audit(_) | Cmd::Health(_)) => {
            hook(h)
        }
        Cmd::Precommit { root } => codeeraser::audit::run_precommit(&cmds::or_cwd(root)),
        Cmd::Commitmsg { file, root } => {
            codeeraser::audit::run_commitmsg(&cmds::or_cwd(root), &file)
        }
        Cmd::Mcp { root } => cmds::serve_cmd("mcp", codeeraser::mcp::serve(&cmds::or_cwd(root))),
        Cmd::Eject { root, yes } => {
            codeeraser::tables::transient(); // eject removes .ce/, never creates it
            codeeraser::eject::run(&cmds::or_cwd(root), yes)
        }
        Cmd::Daemon { root } => cmds::serve_cmd("daemon", daemon::server::serve(&root)),
        Cmd::Ping { root } => cmds::ping_cmd(root),
        Cmd::Update {
            yes,
            installer,
            format,
        } => main_update::update_cmd(yes, installer, format),
        Cmd::Setup(a) => main_setup::setup_cmd(a),
        _ => unreachable!("analysis() owns every other command"),
    }
}

/// The five hook commands: each one's name (for the `--hook` refusal)
/// and the leg it runs.
fn hook(cmd: Cmd) -> ExitCode {
    use codeeraser::{audit, guard, health};
    let (a, name, run): (main_cli::HookArgs, _, fn() -> ExitCode) = match cmd {
        Cmd::Probe(a) => (a, "probe", guard::run_hook),
        Cmd::Settle(a) => (a, "settle", guard::run_settle_hook),
        Cmd::Prompt(a) => (a, "prompt", guard::run_prompt_hook),
        Cmd::Audit(a) => (a, "audit", audit::run_hook),
        Cmd::Health(a) => (a, "health", health::run_hook),
        _ => unreachable!("infra() routes only the hook commands here"),
    };
    cmds::hook_cmd(a.hook, name, run)
}
