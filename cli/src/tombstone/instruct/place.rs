//! Where, not what (plan v2.36 step 4 follow-up; booklet
//! residue-track.md §4.2): a place word or a place item says where a
//! thing is removed from or used in, and binds no name. A free ASCII
//! word of `place_en`, or a free wide run ending with a `zh_place`
//! entry, is a PLACE word (walk.rs). An item is a PLACE ITEM when the
//! free wide run right before it ends with a `zh_place` entry, or the
//! free wide run right after it starts with a `zh_locative` entry whose
//! remainder — past an optional `的` and any `zh_pre_verb` entries — is
//! empty or opens with a `remove_zh` entry (`删掉 Y 里的 X`,
//! `在 Y 里删掉`). A remove form's own run binds the text before the form
//! only when that text, shed of particles and pre-verb words, says what
//! and not where (`what`).

use super::spans::{Sentence, stripped};
use crate::tombstone::frames::Word;
use crate::tombstone::vocab::{entries, has, v};

/// Whether word `k` is a place word (module doc).
pub fn word(s: &Sentence, k: usize) -> bool {
    s.owner[k].is_none()
        && match &s.w[k].0 {
            Word::Ascii(a) => has(v().place_en, a),
            Word::Wide(r) => placed(r),
            _ => false,
        }
}

/// Whether item `j` is a place item (module doc).
pub fn item(s: &Sentence, j: usize) -> bool {
    let mut at = (0..s.w.len()).filter(|&k| s.owner[k] == Some(j));
    let Some(first) = at.next() else {
        return false;
    };
    let last = at.next_back().unwrap_or(first);
    let wide = |k: usize| match (s.w.get(k), s.owner.get(k)) {
        (Some((Word::Wide(r), _)), Some(None)) => Some(r.as_str()),
        _ => None,
    };
    let from = first.checked_sub(1).and_then(wide).is_some_and(placed);
    from || wide(last + 1).is_some_and(located)
}

/// A wide run ending with a `zh_place` entry.
fn placed(run: &str) -> bool {
    entries(v().zh_place).any(|p| run.ends_with(p))
}

/// A wide run opening with a `zh_locative` entry whose remainder, past
/// an optional `的` and any `zh_pre_verb` entries, is empty or opens
/// with a `remove_zh` entry.
fn located(run: &str) -> bool {
    let t = v();
    let Some(rest) = entries(t.zh_locative).find_map(|l| run.strip_prefix(l)) else {
        return false;
    };
    let mut rest = rest.strip_prefix('的').unwrap_or(rest);
    while let Some(x) = entries(t.zh_pre_verb).find_map(|p| rest.strip_prefix(p)) {
        rest = x;
    }
    rest.is_empty() || entries(t.remove_zh).any(|f| rest.starts_with(f))
}

/// What the text before a remove form in its own run binds, as
/// (`own`, its sheds): `own` is the text with its particles stripped
/// (spans::stripped); its SHEDS are every text reachable from it by
/// shedding one `zh_pre_verb` entry from the tail at a time, particles
/// re-stripped, all paths explored (`安全都` → `安全`, `安`) — alternative
/// readings a function word may hide a declared name under, admitted
/// only when declared (spans::Shape::Shed). None — the form stands
/// alone — when `own` is empty or opens with a `zh_place` entry, or
/// when it or any shed is empty or exactly a `zh_locative` or a
/// `zh_head_noun` entry (`把 a 函数和 b 选项删掉` walks back from the form).
pub fn what(before: &str) -> Option<(String, Vec<String>)> {
    let t = v();
    let own = stripped(before);
    let mut sheds: Vec<String> = Vec::new();
    let mut todo = vec![own.clone()];
    while let Some(text) = todo.pop() {
        for p in entries(t.zh_pre_verb) {
            let Some(x) = text.strip_suffix(p).map(stripped) else {
                continue;
            };
            if !sheds.contains(&x) {
                todo.push(x.clone());
                sheds.push(x);
            }
        }
    }
    let empty = |x: &String| x.is_empty() || has(t.zh_locative, x) || super::head::noun(x);
    let place = entries(t.zh_place).any(|p| own.starts_with(p));
    let alone = place || empty(&own) || sheds.iter().any(empty);
    sheds.retain(|x| *x != own);
    (!alone).then_some((own, sheds))
}

#[cfg(test)]
#[path = "../../../tests/unit/tombstone/instruct/place.rs"]
mod tests;
