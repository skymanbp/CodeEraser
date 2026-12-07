//! Negations in a sentence (plan v2.36 steps 3 and 4):
//! the second evidence an instructed name needs on a prose surface
//! (CE.Tombstone.Cost `instructSite`, `negs >= minNegs`), and what keeps
//! a sentence from revoking (revoke.rs). One word cut, two readers: a
//! candidate row counts its bound names that have a negation near them
//! (`negs_near`), a revocation asks whether the sentence carries any
//! negation at all (`negs`).

use crate::tombstone::frames::{Word, spanned};
use crate::tombstone::names::key;
use crate::tombstone::vocab::{entries, has, v};
use std::ops::Range;

/// The sentence's words with their byte ranges (frames::spanned).
type Spanned = Vec<(Word, Range<usize>)>;

/// The negations `sentence` carries, one per word at most: an
/// `avoid_neg_en` phrase (`do not`, `no more`) counts once over the words
/// it covers; any other word counts when it is a word of `negations`,
/// `en_prefix` or `en_suffix`, or — a wide run — when it holds an
/// `avoid_neg_zh` form, starts with a `zh_prefix` form, ends with a
/// `zh_suffix` form, or is a `negations` entry whole.
pub fn negs(sentence: &str) -> usize {
    negations(&spanned(sentence)).len()
}

/// How many of `names` (key and spelling, as a row binds them) have a
/// negation within `reach` words of one of their spans in `sentence`,
/// on either side, with no clause break between. A name's span counts
/// as one position (a negation inside or overlapping it is at distance
/// 0); distance is counted in the sentence's own words (brackets are no
/// words); a negation phrase is as near as its nearest word.
pub fn negs_near(sentence: &str, names: &[(u64, String)], reach: usize) -> usize {
    let w = spanned(sentence);
    let ord = ordinals(&w);
    let negs = negations(&w);
    let near = |span: &Range<usize>| {
        negs.iter().any(|n| {
            apart(&ord, span, n).is_some_and(|d| d <= reach) && !cut(sentence, &w, span, n)
        })
    };
    names
        .iter()
        .filter(|(k, spelling)| spans(&w, *k, spelling).iter().any(near))
        .count()
}

/// The word ranges (indices into the cut) of every negation, in order:
/// a phrase covers its words, a negating word itself.
fn negations(w: &Spanned) -> Vec<Range<usize>> {
    let phrases: Vec<Vec<Word>> = entries(v().avoid_neg_en)
        .map(|p| spanned(p).into_iter().map(|(x, _)| x).collect::<Vec<_>>())
        .filter(|p| !p.is_empty())
        .collect();
    let (mut i, mut out) = (0, Vec::new());
    while i < w.len() {
        let len = phrases
            .iter()
            .find(|p| p.len() <= w.len() - i && p.iter().zip(&w[i..]).all(|(a, (b, _))| a == b))
            .map(Vec::len);
        match len {
            Some(n) => {
                out.push(i..i + n);
                i += n;
            }
            None => {
                if negated(&w[i].0) {
                    out.push(i..i + 1);
                }
                i += 1;
            }
        }
    }
    out
}

/// Every span (word indices) the name stands at: a wide name inside a
/// wide run is that run's word; any other is a window of as many words
/// as its spelling has, keyed to the name's key.
fn spans(w: &Spanned, k: u64, spelling: &str) -> Vec<Range<usize>> {
    let parts = spanned(spelling).len().max(1);
    let wide = !spelling.is_ascii() && parts == 1;
    (0..w.len())
        .filter_map(|i| {
            if wide {
                matches!(&w[i].0, Word::Wide(r) if r.contains(spelling)).then_some(i..i + 1)
            } else {
                let texts: Option<Vec<&str>> =
                    w.get(i..i + parts)?.iter().map(|(x, _)| x.text()).collect();
                (key(&texts?.join("_")) == k).then_some(i..i + parts)
            }
        })
        .collect()
}

/// Each word's ordinal among the sentence's text words (a bracket takes
/// the ordinal of the word after it and counts as none).
fn ordinals(w: &Spanned) -> Vec<usize> {
    let mut n = 0;
    w.iter()
        .map(|(x, _)| {
            let at = n;
            n += usize::from(x.text().is_some());
            at
        })
        .collect()
}

/// The distance in words between two word ranges: 0 when they overlap,
/// else the ordinal gap from the end of the first to the start of the
/// second (adjacent words are 1 apart).
fn apart(ord: &[usize], a: &Range<usize>, b: &Range<usize>) -> Option<usize> {
    if a.start < b.end && b.start < a.end {
        return Some(0);
    }
    let (first, second) = if a.end <= b.start { (a, b) } else { (b, a) };
    ord[second.start].checked_sub(ord[first.end - 1])
}

/// Whether a clause break stands in the raw text between two disjoint
/// word ranges (none between overlapping ones).
fn cut(text: &str, w: &Spanned, a: &Range<usize>, b: &Range<usize>) -> bool {
    if a.start < b.end && b.start < a.end {
        return false;
    }
    let (first, second) = if a.end <= b.start { (a, b) } else { (b, a) };
    text[w[first.end - 1].1.end..w[second.start].1.start]
        .chars()
        .any(|c| v().clause.contains(&c))
}

/// One word that negates on its own.
fn negated(w: &Word) -> bool {
    let t = v();
    match w {
        Word::Ascii(a) => [t.negations, t.en_prefix, t.en_suffix]
            .iter()
            .any(|table| has(table, a)),
        Word::Wide(r) => {
            has(t.negations, r)
                || entries(t.avoid_neg_zh).any(|x| r.contains(x))
                || entries(t.zh_prefix).any(|p| r.starts_with(p))
                || entries(t.zh_suffix).any(|s| r.ends_with(s))
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/tombstone/instruct/negs.rs"]
mod tests;
