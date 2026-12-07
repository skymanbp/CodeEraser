//! Wide names in running text (delivered at step 2, read from step 3):
//! a Chinese sentence is one word, so a live wide name is found by
//! sliding a window of its char count over each wide run and keying
//! what the window holds — the key an instructed wide name carries.

use crate::tombstone::frames::{Word, words};
use crate::tombstone::names::key;
use std::collections::{BTreeMap, BTreeSet};

/// The keys of `live` (wide name keys by char count) that `text` spells:
/// for every wide run of its word cut and every count `c` no longer than
/// the run, each window of `c` chars is keyed and looked up in `live[c]`.
pub fn wide_hits(text: &str, live: &BTreeMap<usize, BTreeSet<u64>>) -> BTreeSet<u64> {
    let mut out = BTreeSet::new();
    for word in words(text) {
        let Word::Wide(run) = word else { continue };
        let chars: Vec<char> = run.chars().collect();
        for (&c, keys) in live.range(1..=chars.len()) {
            let found = chars
                .windows(c)
                .map(|w| key(&w.iter().collect::<String>()))
                .filter(|k| keys.contains(k));
            out.extend(found);
        }
    }
    out
}
