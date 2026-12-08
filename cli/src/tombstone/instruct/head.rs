//! An item's head noun (plan v2.36 step 4 follow-up; booklet
//! residue-track.md §4.2): in `the foo helper and the bar option` the
//! words after each item say what kind of thing it is and belong to the
//! item phrase. A free word right after an item's last word is a HEAD
//! word when it is a `head_noun_en` entry or that entry plus `s`, or a
//! wide run that is a `zh_head_noun` entry, alone or followed by exactly
//! one `zh_join` entry (`函数和`, which also joins).

use super::spans::Sentence;
use crate::tombstone::frames::Word;
use crate::tombstone::vocab::{entries, has, v};

/// Word `k` as a head word: None when it is none; Some(true) when its
/// run ends with a joiner (`函数和`), Some(false) otherwise.
pub fn word(s: &Sentence, k: usize) -> Option<bool> {
    let after_item = k > 0 && s.owner[k - 1].is_some() && s.owner[k].is_none();
    if !after_item {
        return None;
    }
    let t = v();
    match &s.w[k].0 {
        Word::Ascii(a) => {
            let noun = has(t.head_noun_en, a)
                || a.strip_suffix('s').is_some_and(|b| has(t.head_noun_en, b));
            noun.then_some(false)
        }
        Word::Wide(r) if has(t.zh_head_noun, r) => Some(false),
        Word::Wide(r) => entries(t.zh_head_noun)
            .filter_map(|n| r.strip_prefix(n))
            .any(|rest| has(t.zh_join, rest))
            .then_some(true),
        _ => None,
    }
}

/// A wide text that is exactly a `zh_head_noun` entry (place::what: the
/// text before a remove form that names only the kind of thing).
pub fn noun(text: &str) -> bool {
    has(v().zh_head_noun, text)
}
