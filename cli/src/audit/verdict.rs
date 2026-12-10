//! audit/1 wire leg (M9 batch 7 slice 7): hand the per-block touch
//! bits to the core and relay its conviction verdict — the tenth
//! judgment family. Rust computes no policy here: the disjunction
//! (either side touched convicts) and the zero-tolerance threshold
//! both come back on the wire (ADR-008). Unlike the other judged
//! faces this leg serves a FAIL-OPEN surface: every error path
//! answers None, which the Stop/precommit callers already render as
//! a VISIBLE degraded skip (A9f) — a missing core can never block a
//! session, and can never silently pass one either.

use super::novel::Unmeasured;
use crate::config::Config;
use crate::corelink::Link;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::Path;

/// The core's judgment over the touched-block bits, plus the blocks
/// Rust re-labels from the convicted row indices (paths never cross
/// the wire, §5.9.2).
pub struct Verdict {
    /// The zero-tolerance verdict itself — the ONLY block/pass bit.
    pub fail: bool,
    /// Full conviction count (the observe feed and the reason line
    /// both say the true number, not the display cap).
    pub dups: usize,
    /// First 10 convicted blocks; display truncation only.
    pub shown: Vec<crate::dedup::pairs::Block>,
    /// How many convicted blocks the change brought (audit/novel.rs,
    /// the core's `novelRow`), or why that could not be measured — the
    /// audit's verdict stands either way. 0 when nothing convicted.
    pub novel: Result<usize, Unmeasured>,
    /// The token comparisons the novel count was going to cost
    /// (audit/novel.rs `NOVEL_WORK` bounds it): a measurement reading
    /// for the history replay, written nowhere in the feed; 0 when
    /// nothing convicted or the changed tree could not be read.
    pub work: u64,
}

/// What a summary's duplicate count is — the core's `dupState`: the
/// blocks the change brought against HEAD, or every convicted block
/// because the count passed its work bound or could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DupState {
    New = 0,
    PastBound = 1,
    Unread = 2,
}

/// The duplicate blocks a summary reports, and what that number is
/// (never a silent zero, never two numbers under one name).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reported {
    pub blocks: usize,
    pub state: DupState,
}

impl Verdict {
    /// The one count a summary line says for this audit's duplicates.
    pub fn to_report(&self) -> Reported {
        let (blocks, state) = match &self.novel {
            Ok(n) => (*n, DupState::New),
            Err(Unmeasured::Work(_)) => (self.dups, DupState::PastBound),
            Err(Unmeasured::Unread(_)) => (self.dups, DupState::Unread),
        };
        Reported { blocks, state }
    }
}

/// The novel count before it is measured: what `consume` alone knows.
const UNMEASURED: &str = "unmeasured";

/// The audit's core link — the shared head every judged surface
/// speaks (`corelink::judged::open`), demanding audit/1. None = no
/// spawnable core, or a core of another major (refused at hello): the
/// callers' visible degraded skip; local re-judging stays forbidden.
pub(super) fn open() -> Option<Link> {
    let bin = crate::daemon::judge::core_bin()?;
    crate::corelink::judged::open(&bin, "audit/1").ok()
}

/// Measure (set membership per block side), judge (one audit.request
/// over the audit's link), re-label. None = the pipeline, the core
/// or the wire failed — DEGRADED, stamped in the observe entry,
/// never conflated with "no duplicates" (A9f).
fn touched(
    root: &Path,
    changed: &[String],
    cfg: Option<&Config>,
    link: Option<&mut Link>,
) -> Option<Verdict> {
    let (found, _) = crate::dedup::analyze(root, None, None, None).ok()?;
    // a set, not a Vec scan: blocks × changed was O(B·C) string
    // compares on every Stop (~50 M on a large index)
    let touched: HashSet<&str> = changed.iter().map(String::as_str).collect();
    let rows: Vec<[i64; 2]> = found
        .blocks
        .iter()
        .map(|b| {
            [
                i64::from(touched.contains(b.a_file.as_str())),
                i64::from(touched.contains(b.b_file.as_str())),
            ]
        })
        .collect();
    let link = link?;
    let reply = link.request("audit", json!({ "rows": rows })).ok()?;
    let (mut v, convicted) = consume(&reply, &found.blocks)?;
    if !convicted.is_empty() {
        let excludes = cfg.map_or(&[][..], |c| c.exclude.as_slice());
        let bits: Vec<[i64; 2]> = convicted.iter().map(|&i| rows[i]).collect();
        let blocks: Vec<_> = convicted.iter().map(|&i| &found.blocks[i]).collect();
        let counted = super::novel::count(root, (&blocks, &bits), excludes, link);
        (v.novel, v.work) = (counted.novel, counted.work);
    }
    Some(v)
}

/// The reply, consumed: convicted indices re-labelled into their
/// blocks. A degraded reply (over-cap), a `fail` that is no boolean or
/// an out-of-range index anywhere in the list (wire skew) answers None
/// — the callers' degraded path, by design (v2.35 G5, R3-8: an absent
/// `fail` read as a pass, and only the ten shown indices were checked).
/// The convicted indices ride beside the verdict for the novelty count.
fn consume(reply: &Value, blocks: &[crate::dedup::pairs::Block]) -> Option<(Verdict, Vec<usize>)> {
    crate::corelink::judged::degraded(reply).ok()?;
    let fail = reply["fail"].as_bool()?;
    let dups: Vec<usize> = serde_json::from_value(reply["dups"].clone()).ok()?;
    if dups.iter().any(|&i| i >= blocks.len()) {
        return None;
    }
    let shown = dups.iter().take(10).map(|&i| blocks[i].clone()).collect();
    let novel = if dups.is_empty() {
        Ok(0)
    } else {
        Err(Unmeasured::Unread(UNMEASURED.to_string()))
    };
    let v = Verdict {
        fail,
        dups: dups.len(),
        shown,
        novel,
        work: 0,
    };
    Some((v, dups))
}

/// The touched-duplicate verdict: nothing changed is judged clean
/// without a request (None = it degraded, A9f).
pub fn judge(
    root: &Path,
    changed: &[String],
    cfg: Option<&Config>,
    link: Option<&mut Link>,
) -> Option<Verdict> {
    if changed.is_empty() {
        return Some(Verdict {
            fail: false,
            dups: 0,
            shown: Vec::new(),
            novel: Ok(0),
            work: 0,
        });
    }
    touched(root, changed, cfg, link)
}

/// A Stop audit's duplicate verdict over `root` as the Stop leg reads
/// it (the leg's own changed set against HEAD or the empty tree,
/// `changes::changed_set`; the config's exclusions; the audit's own core
/// link) — the history replay's entry (tests `it/audit_novel_replay.rs`):
/// how many changed files the audit read, and its verdict over them.
/// None = git could not answer; a verdict of None = the pipeline or the
/// core could not (A9f).
pub fn stop(root: &Path) -> Option<(usize, Option<Verdict>)> {
    let loaded = Config::load(root);
    let cfg = loaded.as_ref().ok();
    let base = crate::churn::rev_or_empty_tree(root, "HEAD")?;
    let (_, changed, _) = super::changes::changed_set(root, &[base.as_str()], "stop_audit", cfg)?;
    let mut link = (!changed.is_empty()).then(open).flatten();
    Some((changed.len(), judge(root, &changed, cfg, link.as_mut())))
}

#[cfg(test)]
#[path = "../../tests/unit/audit/verdict.rs"]
mod tests;
