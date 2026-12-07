//! Negations in a sentence (plan v2.36 step 3, brief §3): the second
//! evidence an instructed name needs on a prose surface (CE.Tombstone.Cost
//! `instructSite`, `negs >= minNegs`), and what keeps a sentence from
//! revoking (revoke.rs). One count, two readers.

use crate::tombstone::frames::{Word, words};
use crate::tombstone::vocab::{entries, has, v};

/// The negations `sentence` carries, one per word at most: an
/// `avoid_neg_en` phrase (`do not`, `no more`) counts once over the words
/// it covers; any other word counts when it is a word of `negations`,
/// `en_prefix` or `en_suffix`, or — a wide run — when it holds an
/// `avoid_neg_zh` form, starts with a `zh_prefix` form, ends with a
/// `zh_suffix` form, or is a `negations` entry whole.
pub fn negs(sentence: &str) -> usize {
    let w = words(sentence);
    let phrases: Vec<Vec<Word>> = entries(v().avoid_neg_en)
        .map(words)
        .filter(|p| !p.is_empty())
        .collect();
    let (mut i, mut n) = (0, 0);
    while i < w.len() {
        if let Some(p) = phrases.iter().find(|p| w[i..].starts_with(p)) {
            n += 1;
            i += p.len();
            continue;
        }
        n += usize::from(negated(&w[i]));
        i += 1;
    }
    n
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
