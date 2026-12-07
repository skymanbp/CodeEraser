//! Revocation (plan v2.36 step 2): a later prompt that spells a live
//! instructed name again, plainly — in a sentence with no frame, not a
//! keep sentence, and with no negation (negs.rs) — takes the
//! instruction back (`add shipping_fee back to the total`). Pure: the
//! prompt and the session's live keys in, the revoked keys out; the hook
//! folds the live set from the feed (live.rs).

use super::{Live, Reading, negs, sentences, slots, spans, wide_hits};
use crate::tombstone::names::{key, spelled_all};
use std::collections::BTreeSet;

/// The live keys this prompt revokes, ascending. ASCII and mixed keys
/// through the windows names::spelled_all reads, wide keys through
/// wide_hits; a key `reading` (this prompt's own reading) instructs is
/// never revoked. A long prompt (`reading.long`) revokes nothing.
pub fn revoked(prompt: &str, live: &Live, reading: &Reading) -> Vec<u64> {
    let mut out = BTreeSet::new();
    if reading.long {
        return Vec::new();
    }
    for sentence in sentences(prompt).0.into_iter().filter(|s| plain(s)) {
        let spelled = spelled_all(sentence, |k| live.keys.contains_key(&k));
        out.extend(spelled.iter().map(|s| key(s)));
        out.extend(wide_hits(sentence, &live.wide));
    }
    for n in &reading.names {
        out.remove(&n.key);
    }
    out.into_iter().collect()
}

/// A sentence that can revoke: it opens no frame, keeps nothing, and
/// carries no negation (`negs` == 0).
fn plain(sentence: &str) -> bool {
    let s = spans::Sentence::new(sentence);
    slots::frames_of(&s).is_some_and(|f| f.is_empty()) && negs(sentence) == 0
}

#[cfg(test)]
#[path = "../../../tests/unit/tombstone/instruct/revoke.rs"]
mod tests;
