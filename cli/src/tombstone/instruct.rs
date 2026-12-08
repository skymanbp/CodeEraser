//! The instruction reading (plan v2.36 step 2; booklet residue-track.md
//! §4.1–§4.3): which names a user's prompt asks to remove or to avoid.
//! Pure — no I/O; the text exists only for the length of `read`, and
//! what leaves is keys, kind masks, shape masks, char counts and four
//! counters. The vocabulary is the core's (`tombstone` package, 10.1.0:
//! the remove / avoid / keep frames, the particles, the quote pairs, the
//! generic floors and the caps); the word cut, the canonical spelling,
//! the key and the name floor are the tombstone reading's own (frames.rs,
//! names.rs), so an instructed name and an erased one key alike.
//!
//! A prompt is read sentence by sentence (frames::sentences, per line;
//! lines inside a Markdown code fence are pasted material and skipped);
//! a prompt of more than `instruct_prompt_sentences` sentences is pasted
//! material whole and yields nothing (`long`; plan v2.36 step 4).
//! A KEEP sentence — a negation followed by a keep or remove verb, as in
//! `don't delete X` — yields nothing. Otherwise each avoid frame (kind
//! 2) that opens its clause (slots.rs `initial`; plan v2.36 step 4 — any other
//! avoid frame is counted in `not_initial` and its would-be names in
//! `refused`) and each remove frame (kind 1) opens a slot (slots.rs),
//! and a walk from
//! the frame outward (walk.rs) binds the slot's items — quoted spans and
//! identifier runs (spans.rs), a list of them joined by stop words,
//! joiners or clause breaks — or, when it reaches none, plain windows of
//! the words next to the frame. A quoted or identifier candidate past
//! the name floor is a name; a plain one only
//! when the repository declares a unit of that name, or — in a
//! repository with no declared unit at all — when it is long enough to
//! be a name on its own (`min_generic_words` words, or one wide run of
//! `min_generic_wide` chars).

mod head;
mod live;
mod negs;
mod place;
mod revoke;
pub mod slots;
pub mod spans;
pub mod walk;
mod wide;

pub use live::{Binding, Live, LiveKey, SOURCE_AVOID, SOURCE_REMOVE, line};
pub use negs::{negs, negs_near};
pub use revoke::revoked;
pub use wide::{wide_hits, wide_spelled};

use super::Policy;
use super::names::{admitted, key};
use super::vocab::v;
use crate::graph::md::{Fence, FenceLine};
use std::collections::BTreeMap;

/// Frame kinds, the bits of a name's `kind` mask.
pub const REMOVE: u8 = 1;
pub const AVOID: u8 = 2;

/// Candidate shapes, the bits of a name's `shapes` mask: a quoted span,
/// an identifier-shaped token, a plain phrase the repository declares,
/// and a plain phrase admitted by the generic floors.
pub const QUOTED: u8 = 1;
pub const IDENT: u8 = 2;
pub const DECLARED: u8 = 4;
pub const GENERIC: u8 = 8;

/// The repository's declared units, by name key (names::key of the
/// unit's name). An implementation may build its set lazily: `read`
/// asks only when a plain candidate reaches the question.
pub trait Declared {
    /// Whether `key` is the name of a declared unit.
    fn declares(&self, key: u64) -> bool;
    /// Whether the repository declares any unit at all.
    fn any(&self) -> bool;
}

/// One instructed name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub key: u64,
    /// REMOVE | AVOID, or-ed over every frame that bound it.
    pub kind: u8,
    /// QUOTED | IDENT | DECLARED | GENERIC, or-ed likewise.
    pub shapes: u8,
    /// The char count when the canonical spelling is one wide run.
    pub wide: Option<usize>,
}

/// What one prompt yields: the names (ascending by key, at most
/// `instruct_name_cap`) and the counters.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub names: Vec<Name>,
    /// Avoid and remove frames read (keep sentences excluded).
    pub frames: usize,
    /// Avoid frames not read because they do not open their clause.
    pub not_initial: usize,
    /// Keep sentences.
    pub kept: usize,
    /// Candidates that failed admission.
    pub refused: usize,
    /// A cap cut something: the prompt's chars or the names.
    pub clipped: bool,
    /// The prompt has more than `instruct_prompt_sentences` sentences:
    /// nothing was read.
    pub long: bool,
    /// Per frame opened (read, or an avoid frame not read as it does not
    /// open its clause): the vocabulary entry that opened it and whether
    /// a char of its own wide run stands before that entry — the
    /// replay's per-entry aggregates; no feed line carries them.
    pub entries: Vec<(&'static str, bool)>,
}

/// The reading of one prompt.
pub fn read(prompt: &str, policy: &Policy, repo: &dyn Declared) -> Reading {
    let (sentences, clipped) = sentences(prompt);
    let mut reading = Reading {
        clipped,
        long: sentences.len() > v().instruct_prompt_sentences,
        ..Reading::default()
    };
    if reading.long {
        return reading;
    }
    let mut found: BTreeMap<u64, Name> = BTreeMap::new();
    for sentence in sentences {
        let s = spans::Sentence::new(sentence);
        let Some(frames) = slots::frames_of(&s) else {
            reading.kept += 1;
            continue;
        };
        for f in &frames {
            frame(&s, &frames, f, (policy, repo), (&mut reading, &mut found));
        }
    }
    reading.names = found.into_values().collect();
    if reading.names.len() > v().instruct_name_cap {
        reading.names.truncate(v().instruct_name_cap);
        reading.clipped = true;
    }
    reading
}

/// One frame of a sentence: read — its candidates admitted or refused —
/// or, an avoid frame not opening its clause, counted, with every
/// candidate it would bind a refusal.
fn frame(
    s: &spans::Sentence,
    frames: &[slots::Frame],
    f: &slots::Frame,
    (policy, repo): (&Policy, &dyn Declared),
    (reading, found): (&mut Reading, &mut BTreeMap<u64, Name>),
) {
    let read = f.kind != AVOID || f.initial;
    reading.frames += usize::from(read);
    reading.not_initial += usize::from(!read);
    reading.entries.push((f.entry, f.glued));
    for c in walk::candidates(s, frames, f) {
        // a frame not read binds nothing: each candidate, a would-be
        // name or not, is a refusal
        let admitted = admit(&c, policy, repo).filter(|_| read);
        note(found, &c, admitted, &mut reading.refused);
    }
}

/// The sentences a prompt is read by: its first `instruct_char_cap`
/// chars, the lines outside code fences, each cut by frames::sentences;
/// and whether the cap cut anything.
pub fn sentences(prompt: &str) -> (Vec<&str>, bool) {
    let (text, clipped) = clip(prompt);
    let all = unfenced(text)
        .into_iter()
        .flat_map(super::frames::sentences)
        .collect();
    (all, clipped)
}

/// The first `instruct_char_cap` chars, and whether that cut anything.
fn clip(prompt: &str) -> (&str, bool) {
    match prompt.char_indices().nth(v().instruct_char_cap) {
        Some((at, _)) => (&prompt[..at], true),
        None => (prompt, false),
    }
}

/// The lines outside every Markdown code fence (graph::md's fence, the
/// CommonMark run rule the Markdown scanner reads by).
fn unfenced(text: &str) -> Vec<&str> {
    let mut fence = Fence::default();
    text.lines()
        .filter(|l| fence.step(l.trim_start()) == FenceLine::Outside)
        .collect()
}

/// The shape bit a candidate is admitted under, or None.
pub fn admit(c: &spans::Candidate, policy: &Policy, repo: &dyn Declared) -> Option<u8> {
    if !admitted(&c.text, policy) {
        return None;
    }
    match c.shape {
        spans::Shape::Quoted => Some(QUOTED),
        spans::Shape::Ident => Some(IDENT),
        spans::Shape::Plain if repo.any() => repo.declares(key(&c.text)).then_some(DECLARED),
        spans::Shape::Plain => generic(&c.text).then_some(GENERIC),
        // an alternative reading exists to find a declared name under a
        // trailing function word: never by the generic floors
        spans::Shape::Shed => repo.declares(key(&c.text)).then_some(DECLARED),
    }
}

/// A plain phrase long enough to stand as a name in a repository that
/// declares nothing: enough words, or one wide run of enough chars.
fn generic(s: &str) -> bool {
    s.split('_').count() >= v().min_generic_words
        || one_wide_run(s).is_some_and(|n| n >= v().min_generic_wide)
}

/// The char count of a canonical spelling that is ONE wide run (an
/// instructed wide name's, and an erased one's in the feed's
/// `erased_wide`).
pub(crate) fn one_wide_run(s: &str) -> Option<usize> {
    (!s.is_empty() && s.chars().all(|c| !c.is_ascii())).then(|| s.chars().count())
}

/// Record a candidate's outcome: a refusal counts, an admission joins
/// its key's entry (kinds and shapes or-ed).
fn note(
    found: &mut BTreeMap<u64, Name>,
    c: &spans::Candidate,
    shape: Option<u8>,
    refused: &mut usize,
) {
    let Some(shape) = shape else {
        // an alternative reading not declared was never a would-be name
        *refused += usize::from(c.shape != spans::Shape::Shed);
        return;
    };
    let k = key(&c.text);
    let name = found.entry(k).or_insert_with(|| Name {
        key: k,
        kind: 0,
        shapes: 0,
        wide: one_wide_run(&c.text),
    });
    name.kind |= c.kind;
    name.shapes |= shape;
}

#[cfg(test)]
#[path = "../../tests/unit/tombstone/instruct.rs"]
mod tests;
