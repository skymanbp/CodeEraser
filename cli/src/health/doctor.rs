//! The `ce doctor` document (K round step 6) — the diagnostic as
//! DATA, so the console line, the GUI screen and the MCP surface are
//! three renderings of one measurement rather than three
//! measurements that agree most days (§5, no second report form).
//!
//! Every field is measured the way `ce doctor` measures it, which
//! for two of them means deliberately NOT the way SessionStart does:
//! the daemon probe never spawns and the index is peeked rather than
//! opened. A diagnostic that starts a daemon, or that rebuilds the
//! index it claims to be reporting on, is reporting a state it
//! created — the defect this module inherits the fix for.

use crate::corelink;
use crate::i18n::line;
use serde_json::{Value, json};
use std::path::Path;

/// JSON output schema id; bump on shape change (plan §7.1).
pub const SCHEMA_ID: &str = "ce.doctor-report/0.5.0";

/// The whole diagnostic. Never returns an error: a core that will
/// not answer IS the finding, and a doctor that fails outward tells
/// the operator nothing about the thing they came to ask about.
pub fn document(root: &Path, core: &str) -> Value {
    let root = crate::root::project_root(root);
    let loaded = crate::config::Config::load(&root);
    let (degraded, entries) = super::degraded_runs(&root);
    let index = super::index_fact(&root);
    let daemon = super::daemon_fact(&root);
    json!({
        "schema": SCHEMA_ID,
        // the anchor, named: `ce doctor cli` reports the enclosing
        // project, and a silent re-root is half the defect
        "root": root.display().to_string(),
        "ce": {"version": env!("CARGO_PKG_VERSION"), "proto": corelink::PROTO},
        "guard": crate::config::tier_of(&loaded, crate::config::PROMOTED_DEFAULT),
        // 0.4.0 (plan v2.33 step 10): every guard class the hooks read,
        // one row each with the key that sets it — the write guard,
        // flow, tombstone, cancel — so no face shows one class and hides
        // another
        "classes": classes(&loaded),
        // codes and counts, never sentences (plan v2.15): prose on
        // the machine face is prose no face can translate
        "index": {"state": index.0, "files": index.1},
        // 0.3.0 (O64): the client deadline's residue — workers the
        // deadline detached that have not returned (a connect the
        // kernel still holds); 0 in every healthy process, and the
        // one leak the deadline could not close, counted by name
        "daemon": {
            "state": daemon.0,
            "ms": daemon.1,
            "parkedWorkers": crate::daemon::cancel::PARKED.load(std::sync::atomic::Ordering::SeqCst),
        },
        // the total frames the count: the feed is append-only, so a
        // degraded count alone never returns to zero after one
        // incident and reads as a live alarm forever
        "degradedRuns": {"degraded": degraded, "entries": entries},
        "core": core_fact(core),
        "tables": tables_fact(),
    })
}

/// The core's handshake: its version and proto, or the error.
fn core_fact(core: &str) -> Value {
    match corelink::Link::own(core).map(|(_, hello)| hello) {
        Ok(reply) => json!({
            "version": reply.version, "proto": reply.proto, "handshake": true, "error": null,
        }),
        Err(e) => json!({"version": null, "proto": null, "handshake": false, "error": e}),
    }
}

/// 0.5.0 (v2.35 G3, R3-6): the definition package every measuring
/// command and hook gates on. A core can shake hands and still not
/// answer `tables/1` (the 1.9.0–1.9.1 state: doctor green, every
/// measurement refused), so the package is its own fact and its own
/// half of the verdict.
fn tables_fact() -> Value {
    match crate::tables::load() {
        Ok(_) => json!({"ok": true, "reason": null}),
        Err(why) => json!({"ok": false, "reason": why}),
    }
}

/// The diagnostic's verdict: the core shook hands AND its definition
/// package reads — the one bit every face (the console line, the
/// exit code of both forms) folds.
pub fn healthy(d: &Value) -> bool {
    d["core"]["handshake"] == json!(true) && d["tables"]["ok"] == json!(true)
}

/// The guard classes, each `{class, key, tier}`: the tier the hooks
/// enforce, read the way they read it (an unreadable ce.toml renders
/// through `config::tier_of` for all four — never as a deliberate
/// observe). Tombstone, flow and cancel judge a changeset inside a
/// hook, so they have no report family of their own; this row is their
/// face. The cancel class reads each kind that is on with its tier
/// (`commented deny, overridden deny` by the factory table, plan v2.36
/// step 7), or `off` when none is.
fn classes(loaded: &Result<crate::config::Config, String>) -> Value {
    use crate::config::{PROMOTED_DEFAULT, tier_of};
    // the tombstone and cancel rows read the core's factory table: with no
    // package they say `unknown` (the `tables` fact says why) — never the
    // exit `tables::get` takes, which would kill the MCP server and the GUI
    let read = crate::tables::load().is_ok();
    let class = |c: fn(&crate::config::Config) -> String, factory: bool| match loaded {
        Ok(_) if factory && !read => UNKNOWN.to_string(),
        Ok(cfg) => c(cfg),
        Err(_) => tier_of(loaded, "observe"),
    };
    json!([
        {"class": "guard", "key": "[guard] mode", "tier": tier_of(loaded, PROMOTED_DEFAULT)},
        {"class": "flow", "key": "[flow] tier", "tier": class(|c| c.flow.tier().to_string(), false)},
        {"class": "tombstone", "key": "[tombstone] tier",
         "tier": class(|c| c.tombstone.tier().to_string(), true)},
        {"class": "cancel", "key": "[cancel] tier", "tier": class(|c| c.cancel.shown(), true)},
    ])
}

/// A class row's tier when the factory table it needs could not be read.
const UNKNOWN: &str = "unknown";

/// Read one `{state, <count>}` object back out of the document. The
/// console renders from the DOCUMENT, not from a second measurement —
/// that is the whole point of the document existing — so the facts
/// come back through this narrow door rather than being re-probed.
/// An unreadable state defaults to the WORST code, never to a healthy
/// one: a diagnostic that cannot read itself must not report health.
fn fact(v: &Value, count: &str) -> (i64, Option<i64>) {
    (v["state"].as_i64().unwrap_or(3), v[count].as_i64())
}

fn ms_fact(v: &Value) -> (i64, Option<u128>) {
    (
        v["state"].as_i64().unwrap_or(2),
        v["ms"].as_u64().map(u128::from),
    )
}

/// The console RENDERING of the document above, moved here from
/// main_cmds.rs (K step 8) when that file passed its own 300-line
/// gate: a renderer belongs beside the measurement it renders, which
/// is the whole reason this module exists. Returns the lines to print
/// and the handshake bit, so the caller owns the exit code and stdout
/// / stderr split without this function knowing about either.
pub fn console(d: &Value) -> (Vec<String>, bool) {
    let s = |p: &str, k: &str| word(d, p, k);
    let mut out = vec![
        format!("ce {} (proto {})", s("ce", "version"), s("ce", "proto")),
        line(
            "project: {} [ce {} | guard: {} | index: {} | daemon: {}]",
            "项目：{} 〔ce {} | 守卫：{} | 索引：{} | daemon：{}〕",
            &[
                &d["root"].as_str().unwrap_or("?"),
                &s("ce", "version"),
                &d["guard"].as_str().unwrap_or("?"),
                &super::index_words(fact(&d["index"], "files")),
                &super::daemon_words(ms_fact(&d["daemon"])),
            ],
        ),
        line(
            "degraded runs (observe feed): {} of {} entries",
            "降级运行（observe 流水）：{} / {} 条",
            &[
                &d["degradedRuns"]["degraded"],
                &d["degradedRuns"]["entries"],
            ],
        ),
    ];
    out.extend(class_lines(d));
    // rendered only when non-zero: a gauge that reads 0 in every
    // healthy process is noise on the line and a finding otherwise
    if let Some(parked) = d["daemon"]["parkedWorkers"].as_u64().filter(|n| *n > 0) {
        out.push(line(
            "parked daemon workers: {} (past the client deadline, not returned)",
            "滞留的 daemon 工人线程：{} 条（客户端期限已过仍未返回）",
            &[&parked],
        ));
    }
    let (handshake, ok) = handshake_lines(d);
    out.extend(handshake);
    (out, ok)
}

/// The core's line and the handshake verdict, then the package's line
/// when it does not read (last: the line the console sends to stderr
/// is the one that failed), and whether the machine can measure.
fn handshake_lines(d: &Value) -> (Vec<String>, bool) {
    let ok = d["core"]["handshake"] == json!(true);
    let mut out = Vec::new();
    if ok {
        let (version, proto) = (word(d, "core", "version"), word(d, "core", "proto"));
        out.push(format!("ce-core {version} (proto {proto})"));
        // OK/FAILED is this diagnostic's own verdict, not the
        // exit-code vocabulary `check` borrows FAIL/pass from — a
        // reader of an otherwise Chinese report has no reason to
        // know either English word
        out.push(line("handshake: OK", "握手：正常", &[]));
    } else {
        out.push(line(
            "handshake: FAILED — {}",
            "握手：失败 — {}",
            &[&d["core"]["error"].as_str().unwrap_or("?")],
        ));
    }
    if d["tables"]["ok"] != json!(true) {
        out.push(line(
            "definition package: UNAVAILABLE — {}",
            "定义包：不可用 — {}",
            &[&d["tables"]["reason"].as_str().unwrap_or("?")],
        ));
    }
    (out, healthy(d))
}

/// A string fact of the document, `?` when it is absent.
fn word(d: &Value, part: &str, key: &str) -> String {
    d[part][key].as_str().unwrap_or("?").to_string()
}

/// One line per guard class the document lists: its name, the key that
/// sets it and the tier the hooks enforce.
fn class_lines(d: &Value) -> Vec<String> {
    let rows = d["classes"].as_array().into_iter().flatten();
    rows.map(|c| {
        let s = |k: &str| c[k].as_str().unwrap_or("?").to_string();
        line(
            "guard class {} ({}): {}",
            "守卫类 {}（{}）：{}",
            &[&s("class"), &s("key"), &s("tier")],
        )
    })
    .collect()
}
