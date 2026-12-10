//! The Stop / precommit / commitmsg leg of the cancel class (plan v2.36
//! steps 5 and 6): the changeset's pairs — the same git batch the
//! tombstone leg reads (tombstone::loaded) — measured for code left
//! disabled (kinds 0 `commented` through 4 `shell`), ways (u) and (d)
//! reading the flow leg's judgment of each after side (audit/flow.rs)
//! and one request for the before sides of those pairs, judged over the
//! audit's core link (cancel/1), and the `cancel` object the audit's
//! feed line carries.
//! Each kind judges at its own tier (plan v2.36 step 7, leg::Armed); a
//! kind that is off is not measured, and with every kind off the leg
//! returns before it reads a text. The decision reads the core's tier
//! groups: it blocks when the deny kinds' sites exceed the budget
//! (`overDeny`) over a whole measurement, and the Stop face speaks the
//! warn group's (`overWarn`, CE.Audit.Document); no core = a degraded
//! object, never a block.

use super::flow::{Afters, per_file};
use crate::cancel::flowed;
use crate::cancel::leg::{self, Armed, Findings, Flow, Pair, Place};
use crate::cancel::wire::{self, Judged};
use crate::config::Config;
use crate::corelink::Link;
use crate::flow::lower::{Lowered, lower_file};
use crate::tombstone::texts::Loaded;

/// The leg's outcome for one audit event.
pub(super) struct Leg {
    /// The feed object (cancel::leg::Findings::feed_json).
    pub feed: serde_json::Value,
    pub judged: Result<Judged, String>,
    /// Each kind's tier and the class budget.
    pub armed: Armed,
    /// The first judged sites.
    pub shown: Vec<Place>,
    /// Pairs the batch could not read, pairs whose diff was bounded:
    /// an incomplete measurement is recorded, never enforced.
    pub unread: usize,
    pub bounded: usize,
}

impl Leg {
    /// The deny group's condition AND a whole measurement.
    pub fn blocks(&self) -> bool {
        self.unread + self.bounded == 0 && self.judged.as_ref().is_ok_and(|j| j.over_deny)
    }

    /// The leg's row in the audit document (CE.Audit.Document): [state
    /// (1 judged, 2 degraded), sites, each kind's sites in kind order,
    /// budget, tier (the strongest kind's), over, unread, bounded].
    pub fn row(&self) -> [usize; 12] {
        let tier = crate::config::TIERS
            .iter()
            .position(|t| *t == self.armed.mode());
        let j = self.judged.as_ref().ok();
        let kinds = j.map_or([0; 5], |j| j.by_kind().map(|(_, n)| n));
        let mut row = [0; 12];
        row[0] = if j.is_some() { 1 } else { 2 };
        row[1] = j.map_or(0, |j| j.sites.len());
        row[2..7].copy_from_slice(&kinds);
        row[7..].copy_from_slice(&[
            self.armed.budget as usize,
            tier.unwrap_or(0),
            j.map_or(0, |j| usize::from(j.over)),
            self.unread,
            self.bounded,
        ]);
        row
    }

    /// The document's `cancel_tiers` row (plan v2.36 step 7): each kind's
    /// tier code (4 = off), then the core's overWarn and overDeny.
    pub fn tiers_row(&self) -> Vec<usize> {
        let j = self.judged.as_ref().ok();
        let mut row = self.armed.codes();
        row.extend(
            [
                j.is_some_and(|j| j.over_warn),
                j.is_some_and(|j| j.over_deny),
            ]
            .map(usize::from),
        );
        row
    }
}

/// The leg as the audit runs it: None when the class is off, or when
/// git could not pair a change that has files; no candidate row is
/// judged without a request (the core would answer the same zeros).
pub(super) fn leg(
    changed: bool,
    texts: Option<&(Vec<Loaded>, usize)>,
    cfg: Option<&Config>,
    (mut link, afters): (Option<&mut Link>, Afters),
) -> Option<Leg> {
    let armed = leg::armed(cfg)?;
    let (loaded, unread) = match (changed, texts) {
        (false, _) => (&[][..], 0),
        (true, Some((loaded, unread))) => (loaded.as_slice(), *unread),
        (true, None) => return None,
    };
    let pairs: Vec<Pair> = loaded
        .iter()
        .map(|l| Pair {
            rel: &l.rel,
            lang: l.lang,
            before: &l.before,
            after: &l.after,
        })
        .collect();
    let flows = flows(loaded, afters, link.as_deref_mut(), armed.on().flowed());
    let f = leg::measure(&pairs, flows, armed.on());
    let judged = judge(&f, &armed, link);
    let mut feed = f.feed_json(&judged);
    feed["tiers"] = armed.tiers_json();
    if unread > 0 {
        feed["unread_pairs"] = serde_json::json!(unread);
    }
    let shown = judged
        .as_ref()
        .map(|j| f.places(j).take(10).collect())
        .unwrap_or_default();
    Some(Leg {
        feed,
        judged,
        armed,
        shown,
        unread,
        bounded: f.measured.degraded,
    })
}

/// Each pair's flow judgment: the flow leg's after side and, for the
/// pairs it judged, their before sides asked together in one request
/// (the before side's reason first, as crate::cancel::measure_with
/// reads it). The pairs and the after sides are walked together: a
/// pair with no after side, or an after side with no pair, reads none;
/// with kinds 1 and 2 off (`flowed` false) no before side is asked.
fn flows(loaded: &[Loaded], afters: Afters, link: Option<&mut Link>, flowed: bool) -> Vec<Flow> {
    if !flowed {
        return Vec::new();
    }
    let pairs: Vec<_> = loaded.iter().zip(afters).collect();
    let asked = pairs.iter().filter(|(_, a)| a.is_some());
    let befores: Vec<Lowered> = asked.map(|(l, _)| lowered(l)).collect();
    let verdict = match link {
        Some(l) if !befores.is_empty() => crate::flow::wire::judge(l, &befores),
        _ => Err("core unavailable".to_owned()),
    };
    let mut before = per_file(&befores, &verdict).into_iter();
    let pair = |b: Result<_, String>, a: Result<_, String>| {
        Ok(flowed::Findings {
            before: b?,
            after: a?,
        })
    };
    pairs
        .into_iter()
        .map(|(_, a)| {
            let a = a?;
            Some(pair(before.next()?, a))
        })
        .collect()
}

/// A before side's lowering: a side that does not parse has no unit.
fn lowered(l: &Loaded) -> Lowered {
    lower_file(&l.before, l.lang).unwrap_or(Lowered {
        lang: l.lang,
        units: Vec::new(),
        unlowered: Vec::new(),
    })
}

fn judge(f: &Findings, armed: &Armed, link: Option<&mut Link>) -> Result<Judged, String> {
    match (f.measured.rows.is_empty(), link) {
        (true, _) => Ok(Judged::default()),
        (false, Some(l)) => wire::judge(l, &f.measured, armed),
        (false, None) => Err("core unavailable".into()),
    }
}

#[cfg(test)]
#[path = "../../tests/unit/audit/cancel.rs"]
mod tests;
