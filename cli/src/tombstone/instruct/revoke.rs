//! Revocation (plan v2.36 step 2): a later prompt that spells a live
//! instructed name again, plainly — in a sentence with no frame, not a
//! keep sentence, with no negation word, no avoid negation and no
//! absence form — takes the instruction back (`add shipping_fee back
//! to the total`). Pure: the prompt and the session's live keys in, the
//! revoked keys out; the hook folds the live set from the feed.

use super::{Reading, sentences, slots, spans, wide_hits};
use crate::tombstone::frames::{Word, words};
use crate::tombstone::names::{key, spelled_all};
use crate::tombstone::vocab::{entries, has, v};
use std::collections::{BTreeMap, BTreeSet};

/// The session's live instruction keys: every key, and the wide ones
/// again by char count (the shape wide_hits slides).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Live {
    pub keys: BTreeSet<u64>,
    pub wide: BTreeMap<usize, BTreeSet<u64>>,
}

/// The live keys this prompt revokes, ascending. ASCII and mixed keys
/// through the windows names::spelled_all reads, wide keys through
/// wide_hits; a key `reading` (this prompt's own reading) instructs is
/// never revoked.
pub fn revoked(prompt: &str, live: &Live, reading: &Reading) -> Vec<u64> {
    let mut out = BTreeSet::new();
    for sentence in sentences(prompt).0.into_iter().filter(|s| plain(s)) {
        let spelled = spelled_all(sentence, |k| live.keys.contains(&k));
        out.extend(spelled.iter().map(|s| key(s)));
        out.extend(wide_hits(sentence, &live.wide));
    }
    for n in &reading.names {
        out.remove(&n.key);
    }
    out.into_iter().collect()
}

/// A sentence that can revoke: it opens no frame, keeps nothing, and
/// carries no word of `negations`, no `avoid_neg_*` phrase and no
/// Chinese absence form (a `zh_prefix` / `zh_suffix` entry as a word,
/// heading or ending a run).
fn plain(sentence: &str) -> bool {
    let s = spans::Sentence::new(sentence);
    if !slots::frames_of(&s).is_some_and(|f| f.is_empty()) {
        return false;
    }
    let t = v();
    let w: Vec<&Word> = s.w.iter().map(|(x, _)| x).collect();
    let negated = w
        .iter()
        .any(|x| x.text().is_some_and(|x| has(t.negations, x)));
    let avoid_en = entries(t.avoid_neg_en).any(|p| {
        let p = words(p);
        !p.is_empty()
            && w.windows(p.len())
                .any(|win| win.iter().copied().eq(p.iter()))
    });
    let wide = |r: &str| {
        entries(t.avoid_neg_zh).any(|n| r.contains(n))
            || entries(t.zh_prefix).any(|p| r.starts_with(p))
            || entries(t.zh_suffix).any(|x| r.ends_with(x))
    };
    let zh = w.iter().any(|x| matches!(x, Word::Wide(r) if wide(r)));
    !(negated || avoid_en || zh)
}

#[cfg(test)]
#[path = "../../../tests/unit/tombstone/instruct/revoke.rs"]
mod tests;
