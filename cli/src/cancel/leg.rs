//! What a hook leg of the cancel class shares (plan v2.36 step 5): the
//! gate that keeps a kind that is off from reading anything (each kind
//! at its tier since step 7, `Armed`), the
//! measurement over a changeset's pairs with each row's file kept for
//! the faces — each pair's flow judgment the one the leg's flow class
//! already asked (plan v2.36 step 6), never a second request — and the
//! `cancel` object of the observe feed. The PreToolUse
//! leg (guard/cancel.rs) and the Stop / git-hook leg (audit/cancel.rs)
//! both read it; the judgment is the core's (wire.rs).

use super::flowed;
use super::wire::Judged;
use super::{Measured, On, Row};
use crate::config::{Config, KindTier, TIERS};
use crate::scan::lang::Lang;
// the feed's one site cap: a cancel line names as many sites as a
// tombstone line does, and the counts stay exact
use crate::tombstone::SITE_CAP;
use serde_json::{Value, json};

/// What a leg judges with: each kind's tier in kind-code order (None =
/// off, not measured — `[cancel.kinds]`, else `[cancel] tier`, else the
/// core's factory value) and the class budget (declared, or the factory
/// 0).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Armed {
    pub tiers: Vec<KindTier>,
    pub budget: u32,
}

/// The class's kinds and budget when any kind is on, None when every
/// kind is off or the config did not read (a broken ce.toml arms
/// nothing) — the first thing every leg asks, before it reads a file or
/// parses one.
pub fn armed(cfg: Option<&Config>) -> Option<Armed> {
    let c = cfg?;
    let a = Armed {
        tiers: c.cancel.tiers(),
        budget: c.cancel.budget(),
    };
    a.tiers.iter().any(Option::is_some).then_some(a)
}

impl Armed {
    /// Every judged kind at `tier`: the instruments' judgment, which
    /// reads every kind (On::ALL).
    pub fn every(tier: &'static str, budget: u32) -> Armed {
        let kinds = crate::config::cancel_factory().kinds.len();
        Armed {
            tiers: vec![Some(tier); kinds],
            budget,
        }
    }

    /// The kinds a measurement reads.
    pub fn on(&self) -> On {
        let bits = (self.tiers.iter().enumerate())
            .filter(|(_, t)| t.is_some())
            .fold(0u8, |m, (k, _)| m | 1 << k);
        On(bits)
    }

    /// A kind's tier, None when it is off.
    pub fn tier(&self, kind: u8) -> KindTier {
        self.tiers.get(usize::from(kind)).copied().flatten()
    }

    /// The tier knobs cancel/1 reads: `[k + 1, tier code]` for every kind
    /// that is on (CE.Wire.Budget); an off kind sends no row and no knob.
    pub fn knobs(&self) -> Vec<[u64; 2]> {
        (0u8..)
            .zip(&self.tiers)
            .filter_map(|(k, t)| Some([u64::from(k) + 1, code((*t)?) as u64]))
            .collect()
    }

    /// Each kind's tier code as the audit document's `cancel_tiers` row
    /// carries it: the guard's four (0..3), 4 = off.
    pub fn codes(&self) -> Vec<usize> {
        self.tiers.iter().map(|t| t.map_or(4, code)).collect()
    }

    /// The strongest tier any kind is on at: the feed's `mode`.
    pub fn mode(&self) -> &'static str {
        let top = self.tiers.iter().flatten().map(|t| code(t)).max();
        TIERS[top.unwrap_or(0)]
    }

    /// The feed's `tiers` object: each kind that is on, by name.
    pub fn tiers_json(&self) -> Value {
        let on = (0u8..)
            .zip(&self.tiers)
            .filter_map(|(k, t)| Some((kind_name(k), (*t)?)));
        Value::Object(on.map(|(n, t)| (n.to_string(), json!(t))).collect())
    }
}

/// A tier's code among the guard's four.
fn code(tier: &str) -> usize {
    TIERS.iter().position(|t| *t == tier).unwrap_or(0)
}

/// One file of a changeset.
pub struct Pair<'a> {
    pub rel: &'a str,
    pub lang: Lang,
    pub before: &'a str,
    pub after: &'a str,
}

/// A changeset's measurement: every pair's candidates in order, each
/// row's file beside it.
#[derive(Default)]
pub struct Findings {
    pub measured: Measured,
    pub files: Vec<String>,
}

/// A site as the faces name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub file: String,
    pub line: usize,
    pub kind: u8,
}

/// One pair's flow judgment as the caller's flow leg made it, both
/// sides (None: the leg asked none — no unit after, or no flow table).
pub type Flow = Option<Result<flowed::Findings, String>>;

/// Every pair a kind that is `on` reads, measured; `flows[i]` is pair
/// i's flow judgment (a missing entry: none asked, so ways (u) and (d) count the
/// pair in `flow_unread` when it has a unit to read).
pub fn measure(pairs: &[Pair<'_>], mut flows: Vec<Flow>, on: On) -> Findings {
    let mut f = Findings::default();
    for (i, p) in pairs.iter().enumerate() {
        if !(super::commented_reads(p.lang) || super::shell_reads(p.lang)) {
            continue;
        }
        let m = match flows.get_mut(i).and_then(Option::take) {
            Some(found) => {
                let mut judge = flowed::given(found);
                super::measure_on(p.before, p.after, p.lang, &mut judge, on)
            }
            None => {
                let mut judge = |_: &_| Err(super::FLOW_NOT_ASKED.to_owned());
                super::measure_on(p.before, p.after, p.lang, &mut judge, on)
            }
        };
        f.files
            .extend(std::iter::repeat_n(p.rel.to_owned(), m.rows.len()));
        let all = &mut f.measured;
        all.rows.extend(m.rows);
        all.degraded += m.degraded;
        all.unparsed += m.unparsed;
        all.flow_unread += m.flow_unread;
    }
    f
}

impl Findings {
    /// The judged sites as places, in the core's order.
    pub fn places<'f>(&'f self, j: &'f Judged) -> impl Iterator<Item = Place> + 'f {
        j.sites.iter().filter_map(|&i| {
            let row: &Row = self.measured.rows.get(i)?;
            Some(Place {
                file: self.files[i].clone(),
                line: row.line,
                kind: row.kind,
            })
        })
    }

    /// The feed object: the candidate count, the pairs whose diff was
    /// bounded, those a parse error took a line or a unit out of and
    /// those whose flow judgment was not available (each only when any),
    /// and the judgment — the first sites as `file:line kind`, the
    /// per-kind counts, the conditions (`over` and the tier groups'
    /// `overWarn` / `overDeny`) — or the named reason there is none.
    pub fn feed_json(&self, judged: &Result<Judged, String>) -> Value {
        let mut line =
            json!({"rows": self.measured.rows.len(), "judged": self.judged_json(judged)});
        for (k, n) in [
            ("degraded_pairs", self.measured.degraded),
            ("unparsed", self.measured.unparsed),
            ("flow_unread", self.measured.flow_unread),
        ] {
            if n > 0 {
                line[k] = json!(n);
            }
        }
        line
    }

    fn judged_json(&self, judged: &Result<Judged, String>) -> Value {
        match judged {
            Ok(j) => {
                let sites: Vec<String> = self
                    .places(j)
                    .take(SITE_CAP)
                    .map(|p| format!("{}:{} {}", p.file, p.line, kind_name(p.kind)))
                    .collect();
                let mut obj = json!({"sites": sites, "over": j.over, "overWarn": j.over_warn, "overDeny": j.over_deny});
                for (kind, n) in j.by_kind() {
                    obj[kind_name(kind)] = json!(n);
                }
                obj
            }
            Err(why) => json!({"degraded": why}),
        }
    }
}

/// A kind's name on the feed, by kind code: CE.Cancel's `kindNames` as
/// the definition package's `factory` carries them — the only copy this
/// side reads.
pub fn kind_name(kind: u8) -> &'static str {
    let kinds = crate::config::cancel_factory().kinds;
    kinds
        .get(usize::from(kind))
        .map_or("shell", |(name, _)| name)
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/leg.rs"]
mod tests;
