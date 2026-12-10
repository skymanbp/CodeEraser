//! The language and product definitions (plan v2.32 steps 1–2; design
//! booklet docs/reference/authority-track.md §4): the core holds every
//! table this side measures with — each judged language's scan, flow,
//! slot, site and call tables, the language rows, the walk's excludes,
//! the ladders' name tables, the prose vocabularies — and answers them
//! as one package, `tables/1` (proto 7.7.0). This side holds none of
//! them: every reader asks `get()`.
//!
//! The core is the one this process names: the `ce` global `--core`
//! flag (set once, by `core`), else CE_CORE_BIN, a ce-core beside this
//! binary, then PATH — the same answer every judgment family and the
//! daemon resolver give (`corelink::resolve_core`, `core_bin`).
//!
//! Three sources, in order: this process's memory, the cache file
//! `<root>/.ce/tables-<ce>-<proto>.json` (cache.rs), the core. The
//! cache is a copy of one core's answer, kept beside the identity of
//! the core binary that gave it; a stale or damaged copy is fetched
//! again, never refused. No core, or a core older than 7.7.0, refuses
//! the run by name: there is no built-in copy to fall back on (booklet
//! §13 item 7), so a measurement can never run on tables the core
//! does not hold.

mod cache;
mod catalogue;
mod fetch;
pub mod leak;
mod limits;
mod pack;

pub use limits::{CandidateLimits, CloneLimits, DedupLimits, DocdupLimits, Limits, SimilarLimits};
pub use pack::{
    ByLang, Calls, CancelFactory, Compdb, Docdup, Factory, Flags, Fourclass, Keys, KindRow, Ladder,
    LangRow, Languages, Pack, Protocol, Tables, Tombstone, TombstoneFactory, Walk,
};

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// The project whose `.ce/` holds the cache: set by each entry where it
/// resolves its root (the CLI's `or_cwd`, the hook gate, the daemon,
/// the GUI's task body); the first one set wins.
static ANCHOR: OnceLock<PathBuf> = OnceLock::new();

/// The core this process names (the CLI's global `--core`); the first
/// one set wins.
static CORE: OnceLock<String> = OnceLock::new();

/// The package, once read. A refusal is never kept (v2.35 G3, R3-37):
/// a long-lived process — `ce mcp`, the GUI, the daemon — whose first
/// read met no core asks again on its next use, so installing or
/// fixing the core heals it without a restart.
static PACK: OnceLock<Pack> = OnceLock::new();

/// Set by `transient`: read the package, never write the cache.
static TRANSIENT: AtomicBool = AtomicBool::new(false);

/// Read the package without writing the cache file: `ce eject`, whose
/// work is to remove `.ce/`, must not create it (its stray walk reads
/// the build-output table).
pub fn transient() {
    TRANSIENT.store(true, Ordering::Relaxed);
}

/// Name the project whose `.ce/` caches the package. A process that
/// never names one caches under the project around its working
/// directory.
pub fn anchor(root: &Path) {
    let _ = ANCHOR.set(root.to_path_buf());
}

/// Name the core for the whole process: the CLI's global `--core`
/// value, set before any command runs. `"ce-core"` (the flag's
/// default) names none, and the default chain answers.
pub fn core(flag: &str) {
    let _ = CORE.set(flag.to_string());
}

/// The `--core` value the package loader resolves (`"ce-core"` when
/// the process never named one).
pub(crate) fn core_flag() -> &'static str {
    CORE.get().map_or("ce-core", String::as_str)
}

/// The core named by the flag, when one was named: first in the
/// daemon resolver's chain, so one process gives one answer.
pub(crate) fn named_core() -> Option<String> {
    Some(core_flag())
        .filter(|c| *c != "ce-core")
        .map(str::to_string)
}

/// The package, read on first use; Err = the named reason there is
/// none (no core, a core of another major, a package that does not
/// read), asked again on the next call. The hook gate, the GUI, the
/// MCP server and `ce doctor` ask this one, to stay inert or to show
/// the reason; everything else asks `get`.
pub fn load() -> Result<&'static Pack, String> {
    if let Some(pack) = PACK.get() {
        return Ok(pack);
    }
    let root = match ANCHOR.get() {
        Some(root) => root.clone(),
        None => crate::root::project_root(Path::new(".")),
    };
    let pack = fetch::load(&root, !TRANSIENT.load(Ordering::Relaxed))?;
    // two threads that both read keep the first: the same core gave both
    Ok(PACK.get_or_init(|| pack))
}

/// The package. A process without one cannot measure anything, so the
/// run is refused here, by name, exit 2 — the CLI's refusal code.
pub fn get() -> &'static Pack {
    match load() {
        Ok(pack) => pack,
        Err(why) => {
            eprintln!("ce: {why}");
            std::process::exit(2)
        }
    }
}

/// A core's hello against the package in memory: the digest it names
/// must be the one the package was read with. Unequal means the cache
/// check missed a change of core — a defect, named with both numbers
/// and the cache file, never read past. Nothing to compare before the
/// package is read, or with a hello that names no digest.
pub(crate) fn check_hello(core: &str, digest: Option<u64>) -> Result<(), String> {
    match (PACK.get(), digest) {
        (Some(pack), Some(named)) if named != pack.digest => Err(format!(
            "core {core} names tables digest {named}, but this run read {} from {}",
            pack.digest,
            pack.source.display()
        )),
        _ => Ok(()),
    }
}
