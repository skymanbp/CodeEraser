//! The clap surface (split from main.rs at the 300-line dogfood gate
//! when the bilingual help landed, M8-G3b). English help lives in
//! the doc comments exactly as it always did — zero tokens, so the
//! dedup ratchet sees no per-item attribute scaffolding (the
//! attribute-per-variant first draft minted 24 twin blocks and the
//! repo's own gate refused it). Help text answers only what a reader
//! can act on (batch 9 P5): what a command measures or judges,
//! whether it can fail the build, and what it costs — never a plan
//! coordinate the user cannot resolve.

use crate::main_cmds::{DedupArgs, OutFormat};
use crate::main_erase::EraseArgs;
use crate::main_judge::{
    ArchArgs, CloneArgs, DocdupArgs, FlowArgs, JoinArgs, StructureArgs, TrendArgs,
};
use crate::main_merge::MergeArgs;
use crate::main_query::{QueryArgs, RulesArgs};
use crate::main_score::{BaselineArgs, CheckArgs};
use crate::main_setup::SetupArgs;
use crate::main_similar::SimilarArgs;
use clap::{Parser, Subcommand};
use codeeraser::sarif::Findings;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "ce",
    // usage lines otherwise render argv[0] — "ce.exe" on Windows,
    // "ce" elsewhere; the docs gate regenerates the same page on
    // every platform only when the canonical name is pinned
    bin_name = "ce",
    version,
    about = "CodeEraser — erase LLM-induced code & document entropy",
    arg_required_else_help = true
)]
pub(crate) struct Cli {
    /// Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`)
    #[arg(long, global = true, value_parser = ["en", "zh"])]
    pub(crate) lang: Option<String>,
    /// Path to the ce-core executable (default: CE_CORE_BIN, a
    /// ce-core beside this binary, then PATH)
    #[arg(long, global = true, default_value = "ce-core")]
    pub(crate) core: String,
    #[command(subcommand)]
    pub(crate) cmd: Cmd,
}

#[derive(Subcommand)]
pub(crate) enum Cmd {
    /// Environment + project health: ce-core handshake, definition
    /// package, project status line, degradation counter (never
    /// starts the daemon); exit 2 unless both the handshake and the
    /// package hold
    Doctor {
        #[arg(long, value_enum, default_value_t = OutFormat::Console)]
        format: OutFormat,
        /// Project root to report on (default: current directory)
        root: Option<PathBuf>,
    },
    /// Measure size / complexity / readability metrics; levels
    /// graded by the core
    Scan {
        /// Directory to scan (default: current directory)
        path: Option<PathBuf>,
        #[arg(long, value_enum, default_value_t = Findings::Console)]
        format: Findings,
    },
    /// Time-dimension metrics: append vs rewrite, windowed churn,
    /// co-change pairs (report-only; the join consumes them). Costs
    /// minutes on the default window — a git subprocess per commit
    /// and a blame per touched file; progress rides stderr
    Churn {
        /// Repository root (default: current directory)
        root: Option<PathBuf>,
        /// History window in days
        #[arg(long, default_value_t = codeeraser::churn::DEFAULT_DAYS)]
        days: u32,
        #[arg(long, value_enum, default_value_t = OutFormat::Console)]
        format: OutFormat,
    },
    /// Dependency-graph subsystem: --sites lists reference sites
    /// (resolution-free); --mentions refreshes the mention universe
    /// and reports its header; liveness lives under `ce deadcode`
    Graph {
        /// Directory to analyze (default: current directory)
        root: Option<PathBuf>,
        /// List reference sites
        #[arg(long)]
        sites: bool,
        /// Refresh the mention universe (every text file the tree
        /// could reference a name from) and report what it holds
        #[arg(long, conflicts_with = "sites")]
        mentions: bool,
        /// Index database path (default: <root>/.ce/index.db)
        #[arg(long)]
        db: Option<PathBuf>,
        #[arg(long, value_enum, default_value_t = OutFormat::Console)]
        format: OutFormat,
    },
    /// Judge liveness over the cached reference graph: the ladder's
    /// edges, the core's four-way verdicts, the unreferenced files
    /// grouped under their roots (each file's state and the gate's
    /// answer), and the symbol-level advisory (declarations no other
    /// file spells — never a verdict)
    Deadcode {
        /// Directory to judge (default: current directory)
        root: Option<PathBuf>,
        /// Index database path (default: <root>/.ce/index.db)
        #[arg(long)]
        db: Option<PathBuf>,
        #[arg(long, value_enum, default_value_t = OutFormat::Console)]
        format: OutFormat,
        /// Exit 1 when an unreferenced file is in a state
        /// `[deadcode] block` names (the files that block are the roots
        /// of those files); exit 2 when the judgment degraded, or a block
        /// is declared and ce-baseline.json holds no comparison
        /// point; with nothing declared an unreferenced file is listed
        /// and fails nothing
        #[arg(long)]
        check: bool,
    },
    /// T3 near-miss clone judgment: tree edit distance via the
    /// core's clone/1; --units lists the cached unit universe instead
    Clone(CloneArgs),
    /// Documentation-duplication judgment: exact Jaccard via the
    /// core's docdup/1 over the cached live segments
    Docdup(DocdupArgs),
    /// Three-signal join: similarity + graph position + per-unit
    /// churn, file and unit tiers (report-only). Costs a churn window
    /// plus a full index — minutes; progress rides stderr
    Join(JoinArgs),
    /// Tree-scale structure judgment: entropy, axes and findings via
    /// the core's structure/1 (report-only)
    Structure(StructureArgs),
    /// Score trajectory over mainline history: per-commit absolute
    /// check score, cached in the index, rebuildable. Each uncached
    /// commit is a full check in a temp worktree — bound a cold run
    /// with --batch; progress rides stderr
    Trend(TrendArgs),
    /// Same-role advisor: the units most like one unit (or a text),
    /// ranked and role-bitted by the core's similar/1 over the index's
    /// term bags; --widen adds the PPMI associative view (advisory,
    /// never a verdict)
    Similar(SimilarArgs),
    /// Code query: one question in CE Datalog over the index's facts
    /// (files, references, units, clones, mentions, classes), answered
    /// by the core's query/1 with every answer's derivation under
    /// --why; a program error exits 2 (report-only)
    Query(QueryArgs),
    /// Architecture rules as a gate: every `assert` in the rules file
    /// (ce.rules at the root, or `[rules] file`) judged by the core's
    /// query/1, each violation with its witness and derivation; any
    /// violation exits 1, a program error 2
    Rules(RulesArgs),
    /// Dead code inside functions (unreachable statements, dead
    /// stores, unused locals and parameters) judged by the core's
    /// flow/1; --check is its own gate at `[flow] tier` deny (never
    /// part of `ce check`); unused parameters stay advisory
    Flow(FlowArgs),
    /// Clone-merge suggestions: every clone group (T1/T2 families,
    /// T3 pairs) anti-unified by the core's merge/1 — the parameters a
    /// merged function takes, the member kept, the lines saved, and
    /// feasible or why not (advisory, never a verdict)
    Merge(MergeArgs),
    /// Architecture analysis: the directory layers and the arcs to cut
    /// out of their cycles, the file clusters and the files outside
    /// their cluster's directory, per-directory fan-in / fan-out /
    /// instability, and under --impact the files a change reaches —
    /// judged by the core's arch/1 (advisory, never a gate)
    Arch(ArchArgs),
    /// Deterministic two-phase eraser: plan what is provably safe to
    /// erase via the core's erase/1; dry-run by default
    Erase(EraseArgs),
    /// The ratchet gate: judge the repo against ce-baseline.json —
    /// ratchet OR --fail-under floor, either alone fails, and the
    /// console names the held conditions; a subdirectory scopes the
    /// measurement (nothing is persisted)
    Check(CheckArgs),
    /// Persist the core's newBaseline as ce-baseline.json, at the
    /// project root only. Three named acts: none — the violation set
    /// may only shrink; CE_ACCEPT_FENCE=1 — a held fence condition
    /// alone (knobs_digest, rows_dropped) is re-pinned under the
    /// declared knobs;
    /// CE_ACCEPT_BASELINE=1 — re-establish from the current tree,
    /// the one act that creates a missing file. A degraded judgment
    /// is never persisted
    Baseline(BaselineArgs),
    /// Detect T1/T2 clones via the winnowing fingerprint index
    Dedup(DedupArgs),
    /// Run the per-project daemon in the foreground; normally
    /// lazy-started by `ce ping` / hook probes
    Daemon {
        /// Project root to serve
        root: PathBuf,
    },
    /// Round-trip a ping through the project daemon (lazy-starts it)
    Ping {
        /// Project root (default: current directory)
        root: Option<PathBuf>,
    },
    /// PreToolUse cheap gate: read the hook envelope on stdin, probe
    /// the daemon, emit a permission decision per ce.toml [guard] — and
    /// judge the tombstone and flow classes at their own [tombstone]
    /// and [flow] tiers, and each cancel kind at its own tier
    /// ([cancel.kinds], [cancel] tier, or the factory value)
    Probe(HookArgs),
    /// PostToolUse leg: read the hook envelope on stdin; ask a daemon
    /// already running to re-measure the written file in the shared index
    /// (never starts one), and when this session's PreToolUse answered
    /// `ask` for the same tool call, record that the tool ran. Never speaks
    Settle(HookArgs),
    /// UserPromptSubmit leg: read the hook envelope on stdin; record the
    /// names the prompt asks to remove or avoid as fingerprints only
    /// (keys and counts, never text). Never speaks
    Prompt(HookArgs),
    /// Stop audit: net LOC + duplicate blocks touching changed files +
    /// tombstone tier/budget + each cancel kind's tier and the budget +
    /// same-role advisory; blocks the stop only on a deny verdict past its
    /// budget, else says one summary line to the user (systemMessage)
    Audit(HookArgs),
    /// SessionStart health line + daemon warm-up
    Health(HookArgs),
    /// pre-commit gate: staged net LOC, touched duplicates and the
    /// tombstone and cancel classes over the staged set (exit 1 in deny
    /// mode when duplicates are touched, or when the tombstone class or a
    /// cancel kind at deny is past its budget). FAIL-OPEN: with no reachable ce-core, or a ce.toml it
    /// cannot read, it reports the skip and exits 0 — a CI-facing gate
    /// that passes on a missing core
    Precommit {
        /// Repository root (default: current directory)
        root: Option<PathBuf>,
    },
    /// commit-msg gate: `ce precommit` re-run with the message file
    /// git hands the hook as one more surface — a removed name argued
    /// away in the message is a tombstone site like one in a README
    /// (feed and reason name it COMMIT_EDITMSG:line). Wire it as
    /// .git/hooks/commit-msg running `ce commitmsg "$1"`; a PR body
    /// saved to a file is the same surface (a CI recipe, not a hook)
    Commitmsg {
        /// The message file (git's `$1`); its comment lines are ignored
        file: PathBuf,
        /// Repository root (default: current directory)
        root: Option<PathBuf>,
    },
    /// MCP server over stdio: the read-only report face of every
    /// judgment family, plus this machine's and this build's own
    /// diagnostics — none of the tools can write
    Mcp {
        /// Project root the tools operate on (default: current directory)
        root: Option<PathBuf>,
    },
    /// Uninstall project state: .ce/, baseline, pins (dry-run default)
    Eject {
        /// Project root to eject (default: current directory)
        root: Option<PathBuf>,
        /// Actually remove (default: dry run naming every target)
        #[arg(long)]
        yes: bool,
    },
    /// Check for a newer release (exit 0 current / 1 available / 2
    /// unknown); --yes replaces ce and ce-core in place, verified
    /// against the release commit's own SHA256 pins — never a copy
    /// the plugin or cargo owns (those name their own update); with
    /// --yes: exit 0 updated or already current, 2 nothing placed
    Update {
        /// Download and place the verified binaries (default: report only)
        #[arg(long)]
        yes: bool,
        /// With --yes: also save the verified GUI installer to the
        /// temp dir and print its path (running it is your click)
        #[arg(long, requires = "yes")]
        installer: bool,
        #[arg(long, value_enum, default_value_t = OutFormat::Console)]
        format: OutFormat,
    },
    /// Wire this machine's Claude Code to the plugin (register the
    /// marketplace at its `release` ref, install) and say whether this
    /// binary's directory is on PATH; the installers call it, AppImage
    /// / dmg users run it once; --unwire removes only what it added.
    /// Exit 0 wired (a marker that could not be written is said on the
    /// same line) or unwired · 5 already registered, kept and refreshed
    /// · 10 no Claude Code · 11 marketplace add failed · 12 install
    /// failed, or with --unwire a removal failed · 13 the elevated
    /// account is not the logged-in user (nothing done)
    Setup(SetupArgs),
}

/// The one flag every hook command takes.
#[derive(clap::Args)]
pub(crate) struct HookArgs {
    /// Hook mode: read the JSON envelope on stdin (required)
    #[arg(long)]
    pub(crate) hook: bool,
}
