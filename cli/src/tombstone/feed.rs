//! The `tombstone` object of the observe feed (`hookio::OBSERVE_SCHEMA`
//! 0.9.0): the measurement and the judgment side by side, no name text
//! ever. Every producer — the PreToolUse leg, the Stop audit, precommit
//! — writes this one shape; the FPR ledger and the evaluation set read it.

use super::instruct::one_wide_run;
use super::{Findings, Judgment, Row, TOMBSTONE_REV};

/// How many erased keys one feed line carries at most (a whole-file
/// rewrite erases hundreds of names; the session union is a bounded
/// read, so the record is bounded too).
pub const HASH_CAP: usize = 256;
/// How many sites a feed line names; the counts stay exact.
pub const SITE_CAP: usize = 10;

/// The feed object every producer writes: the measurement — the erased
/// count, the candidate rows, the exemptions with their witness (a
/// segment's entry says where it starts) — and the core's judgment
/// under `judged` (the first sites as `file:line kind`, the split,
/// the condition) or the named reason there is none, and the pairs
/// whose line diff was bounded (`degraded_pairs`, when any — recorded,
/// never enforced on); the per-edit leg, which carries names across a
/// session, adds the erased keys (capped), the erased names that are one
/// wide run as `[key, chars]` (`erased_wide`, capped, only when any —
/// the union finds them inside a longer run, instruct::wide_hits) and
/// the session union's size.
pub fn feed_json(f: &Findings, session: Option<usize>, judged: &Judgment) -> serde_json::Value {
    let exempt: Vec<serde_json::Value> = f
        .exempt
        .iter()
        .map(|e| {
            let mut v = serde_json::json!({"file": e.file, "why": e.why.name()});
            if let Some(line) = e.line {
                v["line"] = serde_json::json!(line);
            }
            v
        })
        .collect();
    let mut line = serde_json::json!({
        "rev": TOMBSTONE_REV,
        "erased": f.erased.len(),
        "rows": f.rows.len(),
        "exempt": exempt,
        "judged": judged_json(f, judged),
    });
    if f.degraded_pairs > 0 {
        line["degraded_pairs"] = serde_json::json!(f.degraded_pairs);
    }
    if let Some(carried) = session {
        let hashes: Vec<u64> = f.erased.iter().take(HASH_CAP).map(|n| n.key).collect();
        line["erased_hashes"] = serde_json::json!(hashes);
        let wide = erased_wide(f);
        if !wide.is_empty() {
            line["erased_wide"] = serde_json::json!(wide);
        }
        line["session_erased"] = serde_json::json!(carried);
    }
    line
}

/// The erased names that are one wide run, as `[key, chars]`, capped at
/// HASH_CAP — what a session union keeps to find them inside a longer
/// run later (instruct::wide_hits).
pub fn erased_wide(f: &Findings) -> Vec<[u64; 2]> {
    f.erased
        .iter()
        .filter_map(|n| one_wide_run(&n.text).map(|c| [n.key, c as u64]))
        .take(HASH_CAP)
        .collect()
}

/// The judgment as the feed carries it: the core's answer re-labelled
/// into places — with the sites only an instruction made (`instructed`)
/// and the avoided names mentioned bare (`avoid_bare`), each counted
/// only when any (plan v2.36 step 3) — or the reason there is none.
fn judged_json(f: &Findings, judged: &Judgment) -> serde_json::Value {
    match judged {
        Ok(j) => {
            let sites: Vec<String> = f.judged_rows(j).take(SITE_CAP).map(Row::place).collect();
            let mut v = serde_json::json!({"sites": sites, "label": j.label, "prose": j.prose, "over": j.over});
            for (k, n) in [
                ("instructed", j.instructed.len()),
                ("avoid_bare", j.avoid_bare),
            ] {
                if n > 0 {
                    v[k] = serde_json::json!(n);
                }
            }
            v
        }
        Err(why) => serde_json::json!({"degraded": why}),
    }
}

#[cfg(test)]
#[path = "../../tests/unit/tombstone/feed.rs"]
mod tests;
