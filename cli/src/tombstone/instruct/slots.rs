//! The frames of one sentence and where each one's slot lies (booklet
//! §4.1–§4.2). English frames match on the word cut (`don't` is `don`,
//! `t`); a frame word must stand free (outside every item, spans.rs).
//! Chinese frames match as substrings of one wide run, as frames.rs
//! reads the absence frames.

use super::spans::{Sentence, Spanned, objected, stripped};
use super::{AVOID, REMOVE};
use crate::tombstone::frames::{Word, words};
use crate::tombstone::vocab::{entries, has, v};

/// Where one frame's slot lies (walk.rs reads it).
pub(super) enum Slot {
    /// A walk forward from this word.
    After(usize),
    /// A walk backward from the word before this one.
    Before(usize),
    /// A phrase of the frame's own wide run, bound whole; with `follow`,
    /// then a listing walk forward from that word.
    Wide { text: String, follow: Option<usize> },
}

/// One frame: its kind (REMOVE or AVOID), its words `start..end`, its
/// slot, the vocabulary entry that opened it (an avoid frame's negation,
/// a remove frame's form) and whether a char of its own wide run stands
/// before that entry (`glued`: `特别` holds `别`).
pub(super) struct Frame {
    pub kind: u8,
    pub start: usize,
    pub end: usize,
    pub slot: Slot,
    pub entry: &'static str,
    pub glued: bool,
}

/// The sentence's frames, or None for a keep sentence.
pub(super) fn frames_of(s: &Sentence) -> Option<Vec<Frame>> {
    let w = &s.w;
    let free: Vec<bool> = s.owner.iter().map(Option::is_none).collect();
    if keeps(w, &free) {
        return None;
    }
    let mut out = Vec::new();
    for i in 0..w.len() {
        let mut push = |kind, end, slot, (entry, glued)| {
            out.push(Frame {
                kind,
                start: i,
                end,
                slot,
                entry,
                glued,
            })
        };
        if let Some((len, neg)) = phrase_at(w, &free, i, v().avoid_neg_en)
            && is_word(w, &free, i + len, v().avoid_verb_en)
        {
            push(AVOID, i + len + 1, Slot::After(i + len + 1), (neg, false));
        }
        if let Some((len, form)) = phrase_at(w, &free, i, v().remove_en) {
            push(REMOVE, i + len, Slot::After(i + len), (form, false));
        }
        if let (Word::Wide(run), true) = (&w[i].0, free[i]) {
            wide_frames(w, i, run)
                .into_iter()
                .for_each(|(k, slot, opened)| push(k, i + 1, slot, opened));
        }
    }
    Some(out)
}

/// The longest phrase of `table` whose words, all free, stand at `i`:
/// its length in words and the entry.
fn phrase_at(w: &Spanned, free: &[bool], i: usize, table: Table) -> Option<(usize, &'static str)> {
    entries(table)
        .map(|e| (words(e), e))
        .filter(|(p, _)| {
            !p.is_empty()
                && p.iter()
                    .enumerate()
                    .all(|(k, x)| w.get(i + k).is_some_and(|(y, _)| y == x) && free[i + k])
        })
        .map(|(p, e)| (p.len(), e))
        .max_by_key(|(n, _)| *n)
}

/// Whether word `i` is a free ASCII word of `table`.
fn is_word(w: &Spanned, free: &[bool], i: usize, table: &[&str]) -> bool {
    w.get(i)
        .is_some_and(|(x, _)| free[i] && x.text().is_some_and(|t| has(table, t)))
}

/// A keep sentence: a negation (an `avoid_neg_*` phrase or a word of
/// `negations`) immediately followed by a keep verb or a remove phrase;
/// in Chinese, one run holding `<avoid_neg_zh><keep_verb_zh>` or
/// `<avoid_neg_zh><remove_zh>`.
fn keeps(w: &Spanned, free: &[bool]) -> bool {
    let t = v();
    let english = (0..w.len()).any(|i| {
        let neg = phrase_at(w, free, i, t.avoid_neg_en)
            .map(|(n, _)| n)
            .or_else(|| is_word(w, free, i, t.negations).then_some(1));
        neg.is_some_and(|n| {
            is_word(w, free, i + n, t.keep_verb_en)
                || phrase_at(w, free, i + n, t.remove_en).is_some()
        })
    });
    let chinese = w.iter().zip(free).any(|((x, _), f)| match x {
        Word::Wide(run) => {
            *f && pairs(t.avoid_neg_zh, &[t.keep_verb_zh, t.remove_zh])
                .any(|(_, p)| run.contains(&p))
        }
        _ => false,
    });
    english || chinese
}

/// One vocabulary table of the package.
type Table = &'static [&'static str];

/// Every `<first><second>` concatenation over the given tables, with
/// its first entry.
fn pairs(first: Table, second: &[Table]) -> impl Iterator<Item = (&'static str, String)> + '_ {
    entries(first).flat_map(move |a| {
        second
            .iter()
            .flat_map(move |t| entries(t).map(move |b| (a, format!("{a}{b}"))))
    })
}

/// The Chinese frames of wide run `run` (word `i`). An avoid pair binds
/// the rest of the run and then lists on, or — nothing left — walks the
/// words after it. A remove form binds the rest of the run and lists
/// on; at the run's end it binds the part before it (particles
/// stripped); a form standing alone takes its object (stand_alone). A
/// rest that is only particles (`删掉了`) counts as no rest.
fn wide_frames(w: &Spanned, i: usize, run: &str) -> Vec<(u8, Slot, (&'static str, bool))> {
    let t = v();
    let follow = |rest: &str| Slot::Wide {
        text: rest.to_string(),
        follow: Some(i + 1),
    };
    let mut out = Vec::new();
    for (neg, pair) in pairs(t.avoid_neg_zh, &[t.avoid_verb_zh]) {
        if let Some(p) = run.find(&pair) {
            let rest = &run[p + pair.len()..];
            let slot = if stripped(rest).is_empty() {
                Slot::After(i + 1)
            } else {
                follow(rest)
            };
            out.push((AVOID, slot, (neg, p > 0)));
        }
    }
    for form in entries(t.remove_zh) {
        let Some(p) = run.find(form) else { continue };
        let (before, rest) = (&run[..p], &run[p + form.len()..]);
        let slot = if !stripped(rest).is_empty() {
            follow(rest)
        } else if !stripped(before).is_empty() {
            Slot::Wide {
                text: before.to_string(),
                follow: None,
            }
        } else {
            stand_alone(w, i)
        };
        out.push((REMOVE, slot, (form, p > 0)));
    }
    out
}

/// A remove form standing alone (word `i`, or with nothing but
/// particles before it in its run): it takes what stands before it when
/// an earlier wide word ends with the object marker (`把 X 删掉`), else
/// the words after it, else the words before it.
fn stand_alone(w: &Spanned, i: usize) -> Slot {
    let object = w[..i]
        .iter()
        .any(|(x, _)| matches!(x, Word::Wide(r) if objected(r)));
    if !object && i + 1 < w.len() {
        Slot::After(i + 1)
    } else {
        Slot::Before(i)
    }
}
