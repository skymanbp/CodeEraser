//! Shared hook plumbing: stdin envelope intake and the observe-feed
//! writer. Extracted from three near-identical copies in
//! guard/audit/health after the self-ratchet flagged the envelope
//! family. Hooks are FAIL-OPEN — intake errors surface as None and
//! the caller exits 0.

// Root anchoring lives in crate::root (one ascent for the CLI, MCP,
// GUI and the hooks alike); this is the hooks' own door to it — the
// envelope cwd arrives as a &str, so the door keeps that shape.
// Private: the gate (hookio/inert.rs) is its only caller (no caller
// outside this module remains, so there is no path to keep open).
fn project_root(cwd: &str) -> std::path::PathBuf {
    crate::root::project_root(Path::new(cwd))
}

mod feed;
mod inert;
mod schema;
pub use feed::{already_warned, session_lines};
pub(crate) use inert::degraded;
pub use inert::{Gate, gate};
pub use schema::OBSERVE_SCHEMA;
use std::path::Path;

/// How much envelope the hooks take from stdin. A bare `read_to_string`
/// bounds nothing: an oversized payload is materialized whole, and a
/// writer that never closes parks the PreToolUse path — budgeted at
/// p95 < 1 s — until the harness kills it. Same cap and same stance as
/// the bounded file reader (`tombstone::texts::READ_CAP`, "an unbounded
/// read is an availability hole"); 4 MiB clears the biggest thing an
/// envelope legitimately carries, a Write's whole file body.
const ENVELOPE_CAP: u64 = 4 << 20;

/// The hooks' shared intake gate: envelope in, event name checked,
/// cwd non-empty, root resolved — and ANCHORED. The stanza grew a
/// copy per hook and the dedup gate refused the third — the drift
/// was a class, so the gate is a throat. `base` projects (event,
/// cwd) out of the hook's own envelope type — a closure, because a
/// trait needed one byte-identical impl block per hook and the gate
/// refused THOSE as clones too. None = not for this hook: exit 0.
///
/// The anchor rule is a class policy too (batch-8 review): it lived
/// as one local copy in guard, another in audit, and NO copy in
/// health — the one hook whose lazy daemon spawn plants `.ce/` and
/// a full winnowing index in whatever directory a session happened
/// to start in (a home dir, a drive root). No anchor anywhere up
/// the chain = no project here: every hook stays inert.
pub fn gated_envelope<T: serde::de::DeserializeOwned>(
    event: &str,
    base: impl Fn(&T) -> (&str, &str),
) -> Option<(T, std::path::PathBuf)> {
    match gate(event, base) {
        Gate::Open(env, root) => Some((env, root)),
        Gate::Shut | Gate::Inert(_) => None,
    }
}

/// Why an envelope did not reach its hook. Unreadable stdin is not a
/// hook call at all; an envelope over the cap IS one — the largest
/// Writes — and so is input that is not JSON (Claude Code sent
/// something the hook cannot read): neither passes untraced (v2.35
/// G4, R3-13; release 1.10.0 for the second): the refusal is named and
/// the gate writes it to the feed (inert.rs). All keep the fail-open
/// exit 0.
pub(crate) enum Intake {
    Ignored,
    Refused(String),
}

/// Read the hook envelope from stdin and deserialize it.
pub(crate) fn read_envelope<T: serde::de::DeserializeOwned>() -> Result<T, Intake> {
    parse_envelope(std::io::stdin().lock())
}

/// The bounded intake, split off only so a test can hand it an
/// over-cap reader. Over cap is a named refusal, never a truncated
/// parse: a hook that cannot see the whole envelope must not judge on
/// a prefix of it.
fn parse_envelope<T: serde::de::DeserializeOwned>(src: impl std::io::Read) -> Result<T, Intake> {
    use std::io::Read as _;
    let mut raw = Vec::new();
    // cap + 1: reading one byte past tells us it was truncated
    src.take(ENVELOPE_CAP + 1)
        .read_to_end(&mut raw)
        .map_err(|_| Intake::Ignored)?;
    if raw.len() as u64 > ENVELOPE_CAP {
        let why = format!("hook envelope over the {ENVELOPE_CAP}-byte cap — not judged");
        return Err(Intake::Refused(why));
    }
    serde_json::from_slice(&raw)
        .map_err(|_| Intake::Refused("hook envelope is not JSON — not judged".to_string()))
}

/// The observe feed, root-relative: the one spelling every reader and
/// the writer below join.
pub const OBSERVE_REL: &str = ".ce/observe.ndjson";

/// Append one entry to `<root>/.ce/observe.ndjson` (the untainted M4
/// evaluation feed, plan D2-1), stamping `schema`, `session_id` and
/// `ts_ms`. Failures are swallowed by design: the feed is telemetry,
/// never worth failing a hook over.
///
/// `session` is `None` for producers that genuinely have no session —
/// `ce precommit` / `ce commitmsg` run in a terminal, not as a hook. An EMPTY string
/// is normalized to null here rather than at the call sites, so a
/// payload that omitted `session_id` can never leave a `""` behind
/// that later reads as a real (and shared) session id.
pub fn observe_append(root: &Path, session: Option<&str>, mut line: serde_json::Value) {
    let path = root.join(OBSERVE_REL);
    if path
        .parent()
        .is_some_and(|dir| crate::root::make_state_dir(dir).is_err())
    {
        return;
    }
    let epoch_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    line["schema"] = serde_json::json!(OBSERVE_SCHEMA);
    line["session_id"] = match session.filter(|s| !s.is_empty()) {
        Some(s) => serde_json::json!(s),
        None => serde_json::Value::Null,
    };
    line["ts_ms"] = serde_json::json!(epoch_ms);
    use std::io::Write as _;
    // ONE write_all: `writeln!` gives every fmt fragment its own write()
    // on an unbuffered File, so concurrent hooks interleaved INSIDE a
    // record — and every reader filter_map(ok)'d the wreckage away.
    let record = format!("{line}\n");
    if let Ok(mut fh) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = fh.write_all(record.as_bytes());
    }
}

/// §4.4 B4 anti-bloat budgets — the guard must not itself become a
/// context entropy source. The plan writes budgets in tokens; the
/// hook sees chars, so the conversion rides one declared measurement
/// constant (4 chars/token, the common English heuristic). Deep
/// reports stay on disk (the observe feed) — the clip marker says so.
pub const WARN_BUDGET_TOKENS: usize = 200;
pub const STOP_BUDGET_TOKENS: usize = 400;
const CHARS_PER_TOKEN: usize = 4;

/// The marker `clip` appends. A sentence a person reads, so it
/// answers CE_LANG like the sentence it truncates; its own byte
/// length is what the budget gives back, which is why the cut is
/// computed from it. Named rather than inline so a test can assert
/// the tail without picking a language.
pub fn clip_mark() -> &'static str {
    crate::i18n::t(
        "… (clipped; full report in .ce/observe.ndjson)",
        "…（已截断；完整记录见 .ce/observe.ndjson）",
    )
}

/// Clip an injected reason to its token budget, on a char boundary,
/// with a marker pointing at the on-disk full record.
pub fn clip(reason: &str, budget_tokens: usize) -> String {
    let cap = budget_tokens * CHARS_PER_TOKEN;
    if reason.len() <= cap {
        return reason.to_string();
    }
    let mark = clip_mark();
    let mut cut = cap.saturating_sub(mark.len());
    while cut > 0 && !reason.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}{mark}", &reason[..cut])
}

#[cfg(test)]
#[path = "../tests/unit/hookio.rs"]
mod tests;
