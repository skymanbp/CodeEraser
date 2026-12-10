//! The PreToolUse leg of the tombstone class (plan v2.26 step 4,
//! judged since v2.27 step 4): this edit's (on-disk, applied) pair,
//! measured against the names it erases AND the keys earlier edits of
//! the same session erased — the observe feed is the accumulator, as
//! it is for the warn suppression (hookio::session_lines) — then
//! judged over the daemon's core link (tombstone/2) and recorded. A
//! `tombstone` line lands only when there is something to record: this
//! edit erased a name, one of its surfaces bound a name the session
//! erased before, or it declared such a name again (a REVIVAL, which
//! the union subtracts). The line waits for the hook's decision and
//! carries it as `applied`: a denied write erased nothing, a write
//! left to the person (`ask`) erased something only once the
//! PostToolUse leg recorded the tool running (a `settled` line under
//! the same `tool_use_id`, settle.rs), and a key the erasing file
//! declares again on disk (restored outside the hook path) has stopped
//! being erased. The class
//! speaks at its OWN tier (`[tombstone] tier`, the core's factory value
//! `deny` when undeclared, plan v2.36 step 7), only when the core says
//! the budget (declared, or the factory 0) is exceeded, and only over a
//! WHOLE measurement (a bounded diff reads untouched lines as written);
//! no core = a degraded line, never a decision. Since plan v2.36 step
//! 3 the session's live instructions bind too (instruct::Binding): a
//! site only an instruction made speaks at the factory table's
//! `instructed_cap` (`warn`) at most, whatever the tier — its record
//! holds no event, so no reading carries it higher.

mod session;

use super::envelope::Envelope;
use super::speech::{Fence, Said};
use crate::config::{Config, SILENT_TIER, TIERS};
use crate::daemon::client;
use crate::daemon::proto::Request;
use crate::tombstone::instruct::Binding;
use crate::tombstone::{self, HASH_CAP, Judgment, PairText, Policy, wire};
use std::path::Path;

/// What the leg leaves for the hook (guard.rs `Pending`): the class's
/// reason at its own tier when the condition holds.
pub(super) type Pending = super::Pending<Option<(&'static str, Said)>>;

/// Measure and judge one Write/Edit. Scope is the budget rule's (a
/// judged language, inside the config's walk) and the applied text is
/// the hook's one applied text (applied::apply) — a tool call that is
/// failing on its own measures nothing. `fence` = why the hook
/// judges with the shipped budgets, when it does (budget::fenced).
pub(super) fn observe(
    root: &Path,
    env: &Envelope,
    cfg: Option<&Config>,
    fence: Fence,
    applied: &str,
) -> Option<Pending> {
    let (lang, before) = env.judged_pair(root, cfg)?;
    let rel = crate::scan::walk::rel_str(root, Path::new(&env.tool_input.file_path));
    let policy = cfg.map(|c| Policy::of(root, c)).unwrap_or_default();
    let lines = crate::hookio::session_lines(root, &env.session_id);
    let session = session::keys(&lines, &policy);
    let instructions = cfg.is_none_or(|c| c.tombstone.instructions());
    let binding = match instructions {
        true => Binding::of_session(&lines),
        false => Binding::default(),
    };
    let pair = PairText {
        rel: &rel,
        before: &before,
        after: applied,
        lang,
    };
    let f = tombstone::measure(&[pair], &session, &binding, &policy);
    // the session keys this edit declares again are alive after all
    let declared = tombstone::declared_keys(applied, lang, &policy);
    let revived: Vec<u64> = session
        .keys
        .intersection(&declared)
        .copied()
        .take(HASH_CAP)
        .collect();
    if f.erased.is_empty() && revived.is_empty() && !f.rows.iter().any(|r| r.names > 0) {
        return None;
    }
    let (tier, budget) = knobs(cfg);
    let judged = judge(root, &f, budget);
    let mut line = tombstone::feed_json(&f, Some(session.keys.len()), &judged);
    line["event"] = serde_json::json!("tombstone");
    line["file"] = serde_json::json!(env.tool_input.file_path);
    line["mode"] = serde_json::json!(tier);
    if !revived.is_empty() {
        line["revived_hashes"] = serde_json::json!(revived);
    }
    if !binding.is_empty() {
        line["instructed_live"] = serde_json::json!(binding.len());
    }
    let speak = spoken(&f, &judged, tier, budget, fence);
    Some(Pending { line, speak })
}

/// The class's sentence, or nothing: its tier is not the silent one,
/// the core said `over` (the budget always rides knob 0 since the
/// factory budget is 0), and the measurement was whole — the sites it
/// lists include the instructed ones. Else, under the same tier and
/// wholeness, the core's `overInstructed`: the instructed sentence at
/// the factory cap, never above (plan v2.36 step 3, P2; step 7).
fn spoken(
    f: &tombstone::Findings,
    judged: &Judgment,
    tier: &'static str,
    budget: u32,
    fence: Fence,
) -> Option<(&'static str, Said)> {
    let j = judged.as_ref().ok()?;
    let speaks = tier != SILENT_TIER && f.degraded_pairs == 0;
    if speaks && j.over_instructed && !j.over {
        return Some((capped(tier), instructed(f, j)));
    }
    if !(speaks && j.over) {
        return None;
    }
    let shown = f.judged_rows(j).take(3).cloned().collect();
    let said = Said::Tombstone {
        sites: j.sites.len(),
        budget,
        fence,
        shown,
    };
    Some((tier, said))
}

/// The instructed sentence: the instructed sites, the first three
/// shown, and what the instructions asked (1 remove, 2 avoid, 3 both,
/// from the rows' source bits 4 / 8).
fn instructed(f: &tombstone::Findings, j: &tombstone::Judged) -> Said {
    let rows: Vec<&tombstone::Row> = j.instructed.iter().filter_map(|&i| f.rows.get(i)).collect();
    Said::TombstoneInstructed {
        sites: j.instructed.len(),
        kinds: rows.iter().fold(0, |k, r| k | (r.source >> 2) & 3),
        shown: rows.into_iter().take(3).cloned().collect(),
    }
}

/// The feed line, once the hook has decided at `decided`: `applied` is
/// true when the write goes through, false under deny (that erasure
/// never happened, and session::keys skips the line), null under ask —
/// the person decides, and the PostToolUse leg records what: a
/// `settled` line under the same `tool_use_id` once the tool has run
/// (settle.rs), which `landed` reads.
pub(super) fn record(root: &Path, env: &Envelope, pending: Option<Pending>, decided: &str) {
    let Some(mut p) = pending else {
        return;
    };
    p.line["applied"] = super::applied_of(decided);
    super::feed(root, env, p.line);
}

/// The instruction-only sentence's tier: the class's, held at the
/// factory table's cap.
fn capped(tier: &'static str) -> &'static str {
    let cap = crate::config::static_tier(
        crate::config::tombstone_factory().instructed_cap,
        SILENT_TIER,
    );
    let rank = |t: &str| TIERS.iter().position(|x| *x == t);
    if rank(tier) <= rank(cap) { tier } else { cap }
}

/// The class's tier and budget as declared or the factory's (valid by
/// load); a config that did not read arms nothing — the silent tier.
fn knobs(cfg: Option<&Config>) -> (&'static str, u32) {
    let declared = cfg.map_or(SILENT_TIER, |c| c.tombstone.tier());
    let tier = crate::config::static_tier(declared, SILENT_TIER);
    (tier, cfg.map_or(0, |c| c.tombstone.budget()))
}

/// The judgment over the daemon-owned core link: only the rows and the
/// budget cross the socket, and every failure is named.
fn judge(root: &Path, f: &tombstone::Findings, budget: u32) -> Judgment {
    let rows: Vec<Vec<u64>> = wire::rows(f).iter().map(|r| r.to_vec()).collect();
    let n = rows.len();
    let budget = Some(budget);
    let reply = client::relay(root, &Request::Tombstone { rows, budget })?;
    wire::consume(&reply, n)
}
