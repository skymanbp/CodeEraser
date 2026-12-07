//! The candidate surfaces of one changed side (split from the hub in
//! the codex review batch, 2026-09-04): every label whose absence
//! frame binds a known name and every prose sentence carrying a mark
//! or a known name becomes a row — unless the segment around it is a
//! ledger by itself (role::segment, Markdown only), the third witness.
//! The hub decides which pairs get here (a file in the changelog role
//! never does); this module reads one side.

use super::instruct::{Binding, negs_near, wide_spelled};
use super::names::{self, Erased};
use super::role::{self, Witness};
use super::vocab::v;
use super::{Exempt, Findings, Kind, PairText, Row, frames, surfaces};
use crate::scan::lang::Lang;
use std::collections::{BTreeMap, BTreeSet};

/// Characters of surface text a row keeps for the replay.
const EXCERPT_CHARS: usize = 160;

/// The wire's source bits of an erased name: this changeset's, and one
/// an earlier edit of the session erased (CE.Tombstone.Cost).
const SOURCE_ERASED: u8 = 1;
const SOURCE_SESSION: u8 = 2;

/// The erased keys earlier edits of the session carried in (the
/// PreToolUse leg's union, guard::tombstone): every key, and the ones
/// that are one wide run again by char count, the shape wide_hits
/// slides — a wide name inside a longer run is no window of words.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Session {
    pub keys: BTreeSet<u64>,
    pub wide: BTreeMap<usize, BTreeSet<u64>>,
}

impl Session {
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}

/// What a candidate may bind: this changeset's erased names, the keys
/// the session carried in, and the instruction binding set.
pub(super) struct Known<'a> {
    pub erased: &'a Erased,
    pub session: &'a Session,
    pub binding: &'a Binding,
}

impl Known<'_> {
    /// The source bits of a key: 1 erased here | 2 erased earlier in the
    /// session | 4 instructed remove | 8 instructed avoid; 0 = unknown.
    fn source(&self, k: u64) -> u8 {
        let bit = |on: bool, b: u8| if on { b } else { 0 };
        bit(self.erased.has(k), SOURCE_ERASED)
            | bit(self.session.keys.contains(&k), SOURCE_SESSION)
            | self.binding.source(k)
    }

    fn has(&self, k: u64) -> bool {
        self.source(k) != 0
    }
}

/// Every candidate surface of one side: a label whose frame binds a
/// known name (names = how many DISTINCT ones — a name written twice
/// is one name), and every prose sentence carrying a mark or a known
/// name (the core applies the conjunction). `message` = an after-only
/// surface that is no file (a commit message): its subject line is
/// its one label, and no segment witness reads it.
pub(super) fn of(
    p: &PairText,
    added: &BTreeSet<usize>,
    known: &Known,
    out: &mut Findings,
    message: bool,
) {
    let labels = if message {
        surfaces::subject(p.after)
    } else {
        surfaces::labels(p, added)
    };
    for l in labels {
        label(p, &l, known, out, message);
    }
    for s in surfaces::prose(p, added) {
        let marks = frames::marks(&s.text);
        let bound = bound_names(&s.text, known);
        if marks + bound.len() == 0 {
            continue;
        }
        let surface = Surface {
            line: s.start,
            kind: Kind::Prose,
            marks,
            negs: negs_near(&s.text, &bound, v().neg_reach),
            source: bound.iter().fold(0, |src, (k, _)| src | known.source(*k)),
            names: bound.len(),
            name: bound.first().map_or("", |(_, n)| n.as_str()),
            text: &s.text,
        };
        admit(p, out, surface, message);
    }
}

/// One label's row, when its absence frame binds a known name: the
/// frame's kind, the DISTINCT names it binds and their sources.
fn label(p: &PairText, l: &surfaces::Label, known: &Known, out: &mut Findings, message: bool) {
    let bound: Vec<frames::Candidate> = frames::label_candidates(&frames::words(&l.text))
        .into_iter()
        .filter(|c| known.has(names::key(&c.span.text)))
        .collect();
    let Some(first) = bound.first() else {
        return;
    };
    let kind = if first.bracketed {
        Kind::Bracketed
    } else {
        Kind::Bare
    };
    let keys: BTreeSet<u64> = bound.iter().map(|c| names::key(&c.span.text)).collect();
    let surface = Surface {
        line: l.line,
        kind,
        marks: 0,
        negs: 0,
        source: keys.iter().fold(0, |s, &k| s | known.source(k)),
        names: keys.len(),
        name: &first.span.text,
        text: &l.text,
    };
    admit(p, out, surface, message);
}

/// The distinct known names one sentence spells, one per key with its
/// first spelling: ASCII and mixed spellings through the word windows,
/// this changeset's wide names by substring, the session's and the
/// instructions' wide names through the wide_hits windows.
fn bound_names(text: &str, known: &Known) -> Vec<(u64, String)> {
    let mut seen = BTreeSet::new();
    let spelled = names::spelled_all(text, |k| known.has(k))
        .into_iter()
        .chain(known.erased.wide_all(text).map(str::to_string))
        .map(|n| (names::key(&n), n));
    let windows = [&known.session.wide, &known.binding.wide]
        .into_iter()
        .flat_map(|live| wide_spelled(text, live));
    spelled
        .chain(windows)
        .filter(|(k, _)| seen.insert(*k))
        .collect()
}

/// One candidate surface before the third witness has looked at it.
struct Surface<'a> {
    line: usize,
    kind: Kind,
    marks: usize,
    negs: usize,
    source: u8,
    names: usize,
    name: &'a str,
    text: &'a str,
}

/// A candidate surface becomes a row — unless the segment around it
/// is a ledger by itself (role::segment, Markdown only, never a
/// message), which exempts it and is counted once per segment.
fn admit(p: &PairText, out: &mut Findings, s: Surface, message: bool) {
    let (start, tokens) = if p.lang == Lang::Markdown && !message {
        role::segment(p.after, s.line)
    } else {
        (0, 0)
    };
    if tokens >= role::SEGMENT_TOKENS {
        let e = Exempt {
            file: p.rel.to_string(),
            line: Some(start),
            why: Witness::Segment,
            tokens,
        };
        if !out.exempt.contains(&e) {
            out.exempt.push(e);
        }
        return;
    }
    out.rows.push(Row {
        file: p.rel.to_string(),
        line: s.line,
        kind: s.kind,
        marks: s.marks,
        negs: s.negs,
        source: s.source,
        names: s.names,
        name: s.name.to_string(),
        excerpt: s.text.chars().take(EXCERPT_CHARS).collect(),
        ledger: tokens,
    });
}

#[cfg(test)]
#[path = "../../tests/unit/tombstone/candidates.rs"]
mod tests;
