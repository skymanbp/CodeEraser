//! What a hook leg of the cancel class shares (plan v2.36 step 5): the
//! gate that keeps an undeclared class from reading anything, the
//! measurement over a changeset's pairs with each row's file kept for
//! the faces — each pair's flow judgment the one the leg's flow class
//! already asked (plan v2.36 step 6), never a second request — and the
//! `cancel` object of the observe feed. The PreToolUse
//! leg (guard/cancel.rs) and the Stop / git-hook leg (audit/cancel.rs)
//! both read it; the judgment is the core's (wire.rs).

use super::flowed;
use super::wire::Judged;
use super::{Measured, Row};
use crate::config::Config;
use crate::scan::lang::Lang;
// the feed's one site cap: a cancel line names as many sites as a
// tombstone line does, and the counts stay exact
use crate::tombstone::SITE_CAP;
use serde_json::{Value, json};

/// The class's tier and budget when it is declared, None when it is off
/// — the first thing every leg asks, before it reads a file or parses
/// one.
pub fn armed(cfg: Option<&Config>) -> Option<(&'static str, Option<u32>)> {
    let c = cfg?;
    Some((c.cancel.tier()?, c.cancel.budget))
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

/// Every pair a kind reads, measured; `flows[i]` is pair i's flow
/// judgment (a missing entry: none asked, so ways (u) and (d) count the
/// pair in `flow_unread` when it has a unit to read).
pub fn measure(pairs: &[Pair<'_>], mut flows: Vec<Flow>) -> Findings {
    let mut f = Findings::default();
    for (i, p) in pairs.iter().enumerate() {
        if !(super::commented_reads(p.lang) || super::shell_reads(p.lang)) {
            continue;
        }
        let m = match flows.get_mut(i).and_then(Option::take) {
            Some(found) => {
                super::measure_with(p.before, p.after, p.lang, &mut flowed::given(found))
            }
            None => super::measure(p.before, p.after, p.lang),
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
    /// per-kind counts, the condition — or the named reason there is
    /// none.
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
                let mut obj = json!({"sites": sites, "over": j.over});
                for (kind, n) in j.by_kind() {
                    obj[kind_name(kind)] = json!(n);
                }
                obj
            }
            Err(why) => json!({"degraded": why}),
        }
    }
}

/// A kind's name on the feed (CE.Cancel's `kindNames`), by kind code.
pub const KIND_NAMES: [&str; 5] = ["commented", "switched", "overridden", "inverse", "shell"];

pub fn kind_name(kind: u8) -> &'static str {
    KIND_NAMES
        .get(usize::from(kind))
        .copied()
        .unwrap_or("shell")
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/leg.rs"]
mod tests;
