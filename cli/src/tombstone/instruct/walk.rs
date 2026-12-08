//! What a slot binds (booklet §4.3). A slot is read by a WALK over the
//! sentence's words, from the frame outward, that stops before the next
//! frame. Each word is of one class: an ITEM word (inside a quoted span
//! or an identifier run, spans.rs), a PLACE word (place.rs, checked
//! before the rest), a HEAD word (an item's head noun right after it,
//! head.rs), a STOP word (`stop_en`), a JOIN word (a wide word
//! that is exactly a `zh_join` entry), a VERB (an `avoid_verb_en` or
//! `keep_verb_en` word: the next clause's verb), an OBJECT word (a wide
//! word ending with `zh_object`), or a PLAIN word (any other, brackets
//! included).
//!
//! Forward: an item binds (once) and the walk is then LISTING; stop and
//! join words pass; a verb ends it; a plain word ends it when listing or
//! when a clause break (`clause`) stood in a gap since the last item,
//! and otherwise counts as a leading word — past `join_max` of them the
//! walk ends. A place word ends a listing walk; before any item it
//! passes and makes the next item a place. A place item (place.rs) is
//! passed, never bound, and starts no listing. A head word passes in
//! both directions, never ends a listing and is no leading word. After a
//! clause break an item binds only as a list continuation (`continues`;
//! plan v2.36 step 4 follow-up). Backward mirrors it, except that a clause break in the
//! gap after a word, or an object word, ends the walk at once.
//!
//! When the walk bound no item, the slot binds plain WINDOWS instead:
//! 1..=`join_max` plain words from the slot's edge (leading — or, going
//! backward, trailing — stop and place words skipped; a place word among
//! them leaves no window), inside the walk's reach and within one head
//! run that no clause break, item, bracket or non-plain word interrupts.

use super::slots::{Frame, Slot};
use super::spans::{Candidate, Sentence, Shape, stripped};
use crate::tombstone::frames::Word;
use crate::tombstone::names::canon;
use crate::tombstone::vocab::{has, v};

/// A word's class (module doc).
#[derive(Clone, Copy)]
pub enum Class {
    Item(usize),
    Place,
    /// A head noun after an item; true when its run ends with a joiner.
    Head(bool),
    Stop,
    Join,
    Verb,
    Object,
    Plain,
}

pub fn class(s: &Sentence, k: usize) -> Class {
    let t = v();
    if let Some(j) = s.owner[k] {
        return Class::Item(j);
    }
    if super::place::word(s, k) {
        return Class::Place;
    }
    if let Some(joins) = super::head::word(s, k) {
        return Class::Head(joins);
    }
    match &s.w[k].0 {
        Word::Ascii(a) if has(t.stop_en, a) => Class::Stop,
        Word::Ascii(a) if has(t.avoid_verb_en, a) || has(t.keep_verb_en, a) => Class::Verb,
        Word::Wide(r) if has(t.zh_join, r) => Class::Join,
        Word::Wide(r) if super::spans::objected(r) => Class::Object,
        _ => Class::Plain,
    }
}

/// Whether a clause break stands in the gap between word `k - 1` and
/// word `k` (never inside one item).
pub fn breaks(s: &Sentence, k: usize) -> bool {
    let same = s.owner[k].is_some() && s.owner[k] == s.owner[k - 1];
    !same
        && s.text[s.w[k - 1].1.end..s.w[k].1.start]
            .chars()
            .any(|c| v().clause.contains(&c))
}

/// A walk's state: the items bound (in walk order) and the flags —
/// `place`: a place word passed, the next item is a place; `passing`:
/// the place item whose words are being passed.
#[derive(Default)]
pub struct Walk {
    pub bound: Vec<usize>,
    pub listing: bool,
    pub broke: bool,
    pub lead: usize,
    pub place: bool,
    pub passing: Option<usize>,
}

impl Walk {
    /// Take one word; false when the walk ends before it.
    fn take(&mut self, c: Class) -> bool {
        match c {
            Class::Item(j) => {
                if !self.bound.contains(&j) {
                    self.bound.push(j);
                }
                self.listing = true;
                self.broke = false;
                true
            }
            Class::Place | Class::Head(_) | Class::Stop | Class::Join => true,
            Class::Verb => false,
            Class::Object | Class::Plain => {
                self.lead += 1;
                !(self.listing || self.broke) && self.lead <= v().join_max
            }
        }
    }

    /// Whether a word of item `j` passes as a place item's (place.rs, or
    /// the item after a place word): passed, not bound, no listing.
    fn passes(&mut self, s: &Sentence, j: usize) -> bool {
        if self.passing == Some(j) {
            return true;
        }
        if !(self.place || super::place::item(s, j)) {
            return false;
        }
        self.place = false;
        self.passing = Some(j);
        self.broke = false;
        true
    }
}

/// Whether item `j`, after a clause break, binds as a list continuation:
/// what follows its phrase — the item and the one head word after it, if
/// any — is the sentence's end, a gap holding a clause break, an item,
/// join or place word, or a free word of `list_join_en`; a head run that
/// ends with a joiner is itself the join. Anything else (`is`, a verb, a
/// plain word): the item opens the next clause.
fn continues(s: &Sentence, j: usize) -> bool {
    let mut next = (0..s.w.len())
        .rposition(|k| s.owner[k] == Some(j))
        .map_or(s.w.len(), |last| last + 1);
    match (next < s.w.len()).then(|| class(s, next)) {
        Some(Class::Head(true)) => return true,
        Some(Class::Head(false)) => next += 1,
        _ => {}
    }
    let joins = |k: usize| match (&s.w[k].0, s.owner[k]) {
        (Word::Ascii(a), None) => has(v().list_join_en, a),
        _ => false,
    };
    next == s.w.len()
        || breaks(s, next)
        || joins(next)
        || matches!(class(s, next), Class::Item(_) | Class::Join | Class::Place)
}

/// The forward walk from word `from` to before word `limit`; its state
/// and the first word it did not take.
pub fn forward(s: &Sentence, from: usize, limit: usize, listing: bool) -> (Walk, usize) {
    let mut walk = Walk {
        listing,
        ..Walk::default()
    };
    let mut k = from;
    while k < limit {
        walk.broke |= k > 0 && breaks(s, k);
        let go = match class(s, k) {
            Class::Place if walk.listing => false,
            Class::Place => {
                walk.place = true;
                true
            }
            Class::Item(j) if walk.passes(s, j) => true,
            Class::Item(j) if walk.broke && !continues(s, j) => false,
            c => walk.take(c),
        };
        if !go {
            break;
        }
        k += 1;
    }
    (walk, k)
}

/// The backward walk from the word before `to` down to word `low`; its
/// state and the last word it took.
pub fn backward(s: &Sentence, to: usize, low: usize) -> (Walk, usize) {
    let mut walk = Walk::default();
    let mut k = to;
    while k > low {
        let c = class(s, k - 1);
        if breaks(s, k) || matches!(c, Class::Object) {
            break;
        }
        let go = match c {
            Class::Item(j) if walk.passes(s, j) => true,
            c => walk.take(c),
        };
        if !go {
            break;
        }
        k -= 1;
    }
    (walk, k)
}

/// The plain windows over `order` (word indices from the slot's edge
/// outward, inside the walk's reach): stop and place words at the edge
/// skipped — none at all when a place word is among them — then the
/// head run of plain words, windows of 1..=`join_max` from the edge,
/// each spelled in text order.
fn windows(s: &Sentence, order: impl Iterator<Item = usize>) -> Vec<String> {
    let plain =
        |k: usize| matches!(class(s, k), Class::Plain | Class::Object) && s.w[k].0.text().is_some();
    let mut placed = false;
    let mut run: Vec<usize> = Vec::new();
    for k in order.skip_while(|&k| {
        let c = class(s, k);
        placed |= matches!(c, Class::Place);
        matches!(c, Class::Stop | Class::Place)
    }) {
        let cut = run.last().is_some_and(|&p| breaks(s, p.max(k)));
        if !plain(k) || cut {
            break;
        }
        run.push(k);
    }
    if placed {
        return Vec::new();
    }
    (1..=v().join_max.min(run.len()))
        .map(|n| {
            let mut idx = run[..n].to_vec();
            idx.sort_unstable();
            let parts: Vec<&str> = idx.iter().filter_map(|&k| s.w[k].0.text()).collect();
            parts.join("_")
        })
        .collect()
}

/// Every candidate frame `f`'s slot binds; `frames` are the sentence's
/// frames, which bound every walk.
pub fn candidates(s: &Sentence, frames: &[Frame], f: &Frame) -> Vec<Candidate> {
    let make = |text: &str, shape| Candidate {
        text: canon(text),
        shape,
        kind: f.kind,
    };
    let limit = |from: usize| {
        frames
            .iter()
            .map(|g| g.start)
            .filter(|&st| st >= from)
            .min()
            .unwrap_or(s.w.len())
    };
    let items = |walk: &Walk| -> Vec<Candidate> {
        let it = |&j: &usize| make(s.items[j].body, s.items[j].shape);
        walk.bound.iter().map(it).collect()
    };
    let (walk, plain) = match f.slot {
        Slot::Wide {
            ref text,
            ref alts,
            follow,
        } => {
            let head =
                std::iter::once((text, Shape::Plain)).chain(alts.iter().map(|a| (a, Shape::Shed)));
            let head: Vec<Candidate> = head.map(|(t, shape)| make(&stripped(t), shape)).collect();
            let tail = follow.map_or(Vec::new(), |from| {
                items(&forward(s, from, limit(from), true).0)
            });
            return [head, tail].concat();
        }
        Slot::After(from) => {
            let (walk, edge) = forward(s, from, limit(from), false);
            (walk, windows(s, from..edge))
        }
        Slot::Before(to) => {
            let low = frames.iter().map(|g| g.end).filter(|&e| e <= to).max();
            let (walk, edge) = backward(s, to, low.unwrap_or(0));
            (walk, windows(s, (edge..to).rev()))
        }
    };
    if walk.bound.is_empty() {
        plain.iter().map(|p| make(p, Shape::Plain)).collect()
    } else {
        items(&walk)
    }
}
