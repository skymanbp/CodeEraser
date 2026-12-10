//! The audit's FEED WRITER — one entry per Stop audit or git-hook
//! face run (precommit, commitmsg). Split out of audit.rs at its own 300-line dogfood gate (K
//! step 8): recording what an audit measured is a different job from
//! deciding it, and the field docs here are a WRITER CONTRACT that
//! every reader of .ce/observe.ndjson depends on — those belong with
//! the writer, not folded into the file that judges.

use std::path::Path;

/// One Stop-audit / precommit / commitmsg observe entry. A struct rather than
/// positional parameters: the old signature was already past the
/// scan's fn-params limit of 5.
#[derive(Default)]
pub(super) struct AuditEvent<'a> {
    pub event: &'a str,
    pub mode: &'a str,
    /// None for the git-hook faces (`ce precommit` / `ce commitmsg`)
    /// — see the call site.
    pub session: Option<&'a str>,
    pub net_loc: i64,
    pub changed: usize,
    /// None = the dedup pipeline failed (A9f degraded), never
    /// flattened into "zero duplicates".
    pub dups: Option<usize>,
    /// WRITER CONTRACT — OPTIONAL, additive (0.16.0, plan v2.36 step
    /// 7): how many of the `dup_blocks` the change brought
    /// (audit/novel.rs) — written as `novel_blocks`, or as
    /// `novel_unread` naming why it could not be counted; both ABSENT
    /// when `dup_blocks` is 0, so such a line is the line it was.
    pub novel: Option<&'a Result<usize, super::novel::Unmeasured>>,
    /// M4 informational four-class report (Stop only; absent on the
    /// precommit path).
    pub fourclass: Option<serde_json::Value>,
    /// WRITER CONTRACT — OPTIONAL, additive (0.8.0): the tombstone
    /// measurement of the same diff (tombstone::feed_json without the
    /// per-edit keys); absent when git could not pair the change.
    pub tombstone: Option<serde_json::Value>,
    /// WRITER CONTRACT — OPTIONAL, additive (0.10.0): the same-role
    /// advisor's object on a stop_audit line (audit/similar.rs) —
    /// `rev`, `new_units`, `queried`, `rows` of `{unit, twin, score}`
    /// for the added units whose top-1 the core judged same-role, and
    /// `degraded` naming why the core did not judge; ABSENT when the
    /// session added no unit or nothing was same-role.
    pub similar: Option<serde_json::Value>,
    /// WRITER CONTRACT — OPTIONAL, additive (0.12.0): the flow class's
    /// object on every audit line (audit/flow.rs) — `files`, `units`,
    /// `findings`, `kinds` by name, `judged`, or `degraded` naming why
    /// the core did not judge; ABSENT when no changed file holds a unit.
    pub flow: Option<serde_json::Value>,
    /// WRITER CONTRACT — OPTIONAL, additive (0.16.0): the cancel class's
    /// object on every audit line (audit/cancel.rs) — `rows`, `judged`
    /// (`sites`, the five kinds' counts, `over`, `overWarn`, `overDeny`)
    /// or `judged.degraded`, `tiers` (each kind that is on, by name),
    /// `degraded_pairs` / `unparsed` / `unread_pairs` when any; ABSENT
    /// when every kind is off (plan v2.36 step 7: each kind at its own
    /// tier, the factory value unless declared).
    pub cancel: Option<serde_json::Value>,
    /// WRITER CONTRACT — OPTIONAL, additive: present only on a
    /// stop_audit line whose audit measured NOTHING, where the
    /// net_loc / changed_files / dup_blocks zeros are placeholders,
    /// not findings. A reader counting session coverage counts the
    /// line; one summing LOC drops it FIRST. Values: "loop_guard"
    /// (a prior Stop already blocked), "no_git" (no repo to diff).
    pub skipped: Option<&'a str>,
    /// WRITER CONTRACT — OPTIONAL, additive: the declared submodules
    /// (gitmodules.rs) this audit could NOT measure because their
    /// checkout is unseated, ce-root-relative. The line's numbers are
    /// the parent's real measurement — PARTIAL, never `skipped` (that
    /// field voids the whole line for a LOC-summing reader); a reader
    /// judging a session's coverage treats a non-empty list as a
    /// named shortfall, the audit's mirror of trend's by-name refusal.
    pub unmeasured: Vec<String>,
}

pub(super) fn observe_log(root: &Path, ev: AuditEvent) {
    let mut line = serde_json::json!({
        "event": ev.event,
        "mode": ev.mode,
        "net_loc": ev.net_loc,
        "changed_files": ev.changed,
        "degraded": ev.dups.is_none(),
        "dup_blocks": ev.dups.unwrap_or(0),
    });
    if ev.dups.is_some_and(|n| n > 0) {
        match ev.novel {
            Some(Ok(n)) => line["novel_blocks"] = serde_json::json!(n),
            Some(Err(why)) => line["novel_unread"] = serde_json::json!(why.words()),
            None => {}
        }
    }
    if let Some(why) = ev.skipped {
        line["skipped"] = serde_json::json!(why);
    }
    if !ev.unmeasured.is_empty() {
        line["unmeasured"] = serde_json::json!(ev.unmeasured);
    }
    if let Some(fc) = ev.fourclass {
        line["fourclass"] = fc;
    }
    if let Some(t) = ev.tombstone {
        line["tombstone"] = t;
    }
    if let Some(s) = ev.similar {
        line["similar"] = s;
    }
    if let Some(f) = ev.flow {
        line["flow"] = f;
    }
    if let Some(c) = ev.cancel {
        line["cancel"] = c;
    }
    crate::hookio::observe_append(root, ev.session, line);
}
