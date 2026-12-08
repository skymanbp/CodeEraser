//! The Stop / precommit / commitmsg leg of the cancel class (plan v2.36
//! step 5): the changeset's pairs — the same git batch the tombstone leg
//! reads (tombstone::loaded) — measured for code left disabled (kind 0
//! `commented`, kind 4 `shell`), judged over the audit's core link
//! (cancel/1), and the `cancel` object the audit's feed line carries.
//! OFF unless `[cancel] tier` is declared: then the leg returns before it
//! reads a text. The decision reads two bits — the class's tier and the
//! core's `over` — and blocks only when both say so over a whole
//! measurement; no core = a degraded object, never a block.

use crate::cancel::leg::{self, Findings, Pair, Place};
use crate::cancel::wire::{self, Judged};
use crate::config::Config;
use crate::corelink::Link;
use crate::tombstone::texts::Loaded;

/// The leg's outcome for one audit event.
pub(super) struct Leg {
    /// The feed object (cancel::leg::Findings::feed_json).
    pub feed: serde_json::Value,
    pub judged: Result<Judged, String>,
    /// The class's declared tier.
    pub tier: &'static str,
    pub budget: Option<u32>,
    /// The first judged sites.
    pub shown: Vec<Place>,
    /// Pairs the batch could not read, pairs whose diff was bounded:
    /// an incomplete measurement is recorded, never enforced.
    pub unread: usize,
    pub bounded: usize,
}

impl Leg {
    /// The deny tier AND the core's condition AND a whole measurement.
    pub fn blocks(&self) -> bool {
        self.unread + self.bounded == 0
            && self.tier == "deny"
            && self.judged.as_ref().is_ok_and(|j| j.over)
    }

    /// The leg's row in the audit document (CE.Audit.Document): [state
    /// (1 judged, 2 degraded), sites, commented, shell, budget, tier,
    /// over, unread, bounded].
    pub fn row(&self) -> [usize; 9] {
        let tier = crate::config::TIERS.iter().position(|t| *t == self.tier);
        let j = self.judged.as_ref().ok();
        let count = |f: fn(&Judged) -> usize| j.map_or(0, f);
        [
            if j.is_some() { 1 } else { 2 },
            count(|j| j.sites.len()),
            count(|j| j.commented),
            count(|j| j.shell),
            self.budget.map_or(0, |b| b as usize),
            tier.unwrap_or(0),
            count(|j| usize::from(j.over)),
            self.unread,
            self.bounded,
        ]
    }
}

/// The leg as the audit runs it: None when the class is off, or when
/// git could not pair a change that has files; no candidate row is
/// judged without a request (the core would answer the same zeros).
pub(super) fn leg(
    changed: bool,
    texts: Option<&(Vec<Loaded>, usize)>,
    cfg: Option<&Config>,
    link: Option<&mut Link>,
) -> Option<Leg> {
    let (tier, budget) = leg::armed(cfg)?;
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
    let f = leg::measure(&pairs);
    let judged = judge(&f, budget, link);
    let mut feed = f.feed_json(&judged);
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
        tier,
        budget,
        shown,
        unread,
        bounded: f.measured.degraded,
    })
}

fn judge(f: &Findings, budget: Option<u32>, link: Option<&mut Link>) -> Result<Judged, String> {
    match (f.measured.rows.is_empty(), link) {
        (true, _) => Ok(Judged::default()),
        (false, Some(l)) => wire::judge(l, &f.measured, budget),
        (false, None) => Err("core unavailable".into()),
    }
}
