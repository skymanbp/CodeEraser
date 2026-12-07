//! Reading a surface through the vocabulary (vocab.rs): the word cut
//! every reader shares, the windows a name is spelled in, the frame
//! candidates a label yields, and the retrospective-mark test for
//! prose. Nothing here knows what was erased — the hub (mod.rs) joins
//! these readings with names.rs.

use super::vocab::{entries, has, v};
use std::ops::Range;

/// One token of a surface: a bracket, an ASCII word (lower-cased; cut
/// at `_` `-` `$`, at any non-alphanumeric, and at a camel rise), or
/// a whole non-ASCII run (a Chinese phrase is one token — the
/// segmentation limit the spec states rather than solves).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Word {
    Open,
    Close,
    Ascii(String),
    Wide(String),
}

impl Word {
    fn ascii(&self) -> Option<&str> {
        match self {
            Word::Ascii(a) => Some(a),
            _ => None,
        }
    }

    /// The spelling of a word that can be part of a name.
    pub fn text(&self) -> Option<&str> {
        match self {
            Word::Ascii(s) | Word::Wide(s) => Some(s),
            _ => None,
        }
    }
}

/// The cut in progress: the ASCII word and the wide run being built and
/// where each began, and the raw last ASCII char (for the camel test).
#[derive(Default)]
struct Cut {
    ascii: (String, usize),
    wide: (String, usize),
    last: Option<char>,
}

/// Each word with the byte range of the surface it was cut from.
type Spanned = Vec<(Word, Range<usize>)>;

/// Push the word a buffer holds, ending at byte `end`, and empty it.
fn take(buf: &mut (String, usize), end: usize, out: &mut Spanned, make: fn(String) -> Word) {
    if !buf.0.is_empty() {
        out.push((make(std::mem::take(&mut buf.0)), buf.1..end));
    }
}

/// Append `c` at byte `i` to a buffer, noting where a fresh one began.
fn grow(buf: &mut (String, usize), c: char, i: usize) {
    if buf.0.is_empty() {
        buf.1 = i;
    }
    buf.0.push(c);
}

impl Cut {
    fn ascii(&mut self, raw: char, i: usize, out: &mut Spanned) {
        take(&mut self.wide, i, out, Word::Wide);
        let rises = raw.is_ascii_uppercase()
            && self
                .last
                .is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit());
        if rises {
            self.flush_ascii(i, out);
        }
        grow(&mut self.ascii, raw.to_ascii_lowercase(), i);
        self.last = Some(raw);
    }

    fn wide(&mut self, c: char, i: usize, out: &mut Spanned) {
        self.flush_ascii(i, out);
        grow(&mut self.wide, c, i);
    }

    fn flush_ascii(&mut self, i: usize, out: &mut Spanned) {
        take(&mut self.ascii, i, out, Word::Ascii);
        self.last = None;
    }

    fn flush(&mut self, i: usize, out: &mut Spanned) {
        self.flush_ascii(i, out);
        take(&mut self.wide, i, out, Word::Wide);
    }
}

/// The word cut of a surface, left to right.
pub fn words(s: &str) -> Vec<Word> {
    spanned(s).into_iter().map(|(w, _)| w).collect()
}

/// The word cut with each word's byte range in `s`: the one cut, for a
/// reader that must find a word in the raw text (instruct.rs).
pub fn spanned(s: &str) -> Spanned {
    let mut out = Vec::new();
    let mut cut = Cut::default();
    for (i, c) in s.char_indices() {
        if c.is_ascii_alphanumeric() {
            cut.ascii(c, i, &mut out);
        } else if c.is_alphanumeric() {
            cut.wide(c, i, &mut out);
        } else {
            cut.flush(i, &mut out);
            let bracket = if v().open.contains(&c) {
                Some(Word::Open)
            } else {
                v().close.contains(&c).then_some(Word::Close)
            };
            out.extend(bracket.map(|b| (b, i..i + c.len_utf8())));
        }
    }
    cut.flush(s.len(), &mut out);
    out
}

/// One spelling a surface offers: the words `w[at..at + len]`,
/// `_`-joined.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub at: usize,
    pub len: usize,
    pub text: String,
}

/// None when the window runs off the end or over a bracket.
fn span(w: &[Word], at: usize, len: usize) -> Option<Span> {
    let parts: Option<Vec<&str>> = (at..at + len).map(|j| w.get(j)?.text()).collect();
    parts.map(|p| Span {
        at,
        len,
        text: p.join("_"),
    })
}

/// Every window of 1..=`join_max` adjacent words; a bracket or the end
/// cuts a window short.
pub fn windows(w: &[Word]) -> Vec<Span> {
    (0..w.len())
        .flat_map(|at| (1..=v().join_max).filter_map(move |len| span(w, at, len)))
        .collect()
}

/// A name an absence frame binds, and whether the frame is
/// parenthesized.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub span: Span,
    pub bracketed: bool,
}

/// Where the X slot of a prefix frame at `j` starts: the next word,
/// or the one after for `no more`; None when `w[j]` opens no frame.
/// A Chinese prefix counts here only as a word of its own (`无 cache`,
/// `无cache`): inside one run (`无东坡肉`) it is wide_frames' job.
fn slot_after(w: &[Word], j: usize) -> Option<usize> {
    let opens = match &w[j] {
        Word::Ascii(a) => has(v().en_prefix, a),
        Word::Wide(r) => has(v().zh_prefix, r),
        _ => false,
    };
    if !opens {
        return None;
    }
    let more = w[j].ascii() == Some("no") && w.get(j + 1).and_then(Word::ascii) == Some("more");
    Some(if more { j + 2 } else { j + 1 })
}

/// A suffix frame closes at `w`: an English suffix word, or a Chinese
/// suffix form standing as a word of its own (`cache已移除`, the mirror
/// of `无 cache`); inside one run (`东坡肉已移除`) it is wide_frames' job.
fn closes(w: &Word) -> bool {
    match w {
        Word::Ascii(a) => has(v().en_suffix, a),
        Word::Wide(r) => has(v().zh_suffix, r),
        _ => false,
    }
}

/// Every name a label's absence frames bind: `(no Dongpo Pork)`
/// yields `dongpo` and `dongpo_pork` (bracketed), `cook_without_dongpo`
/// yields `dongpo` (bare), `番茄炒蛋（无东坡肉）` yields `东坡肉`
/// (bracketed). A prefix binds the 1..=`join_max` words after it (`no
/// more` counts as one prefix), a suffix the words before it, and a
/// Chinese prefix or suffix form binds the rest of its own run. The
/// candidates are spellings; the hub keys them (names::key) and asks
/// the erased set — a candidate that names nothing erased is nothing.
pub fn label_candidates(w: &[Word]) -> Vec<Candidate> {
    let mut out = Vec::new();
    for j in 0..w.len() {
        let bracketed = inside_brackets(w, j);
        let mut push = |s: Option<Span>| out.extend(s.map(|span| Candidate { span, bracketed }));
        if let Some(from) = slot_after(w, j) {
            (1..=v().join_max).for_each(|len| push(span(w, from, len)));
        }
        if closes(&w[j]) {
            (1..=v().join_max)
                .for_each(|len| push(j.checked_sub(len).and_then(|at| span(w, at, len))));
        }
        if let Word::Wide(r) = &w[j] {
            let own = |text| {
                Some(Span {
                    at: j,
                    len: 1,
                    text,
                })
            };
            wide_frames(r).into_iter().for_each(|text| push(own(text)));
        }
    }
    out
}

/// Inside a bracket pair: the nearest bracket before `i` opens and
/// the nearest after `i` closes.
fn inside_brackets(w: &[Word], i: usize) -> bool {
    let bracket = |x: &&Word| matches!(x, Word::Open | Word::Close);
    let before = w[..i].iter().rev().find(bracket);
    let after = w[i + 1..].iter().find(bracket);
    matches!(before, Some(Word::Open)) && matches!(after, Some(Word::Close))
}

/// A wide run as a frame: a Chinese prefix form opens it or a suffix
/// form closes it, and the rest of the run is the name.
fn wide_frames(r: &str) -> Vec<String> {
    let heads = entries(v().zh_prefix).filter_map(|p| r.strip_prefix(p));
    let tails = entries(v().zh_suffix).filter_map(|s| r.strip_suffix(s));
    heads
        .chain(tails)
        .filter(|x| !x.is_empty())
        .map(str::to_string)
        .collect()
}

/// The sentences of a prose text: cut after `.`, `!`, `?`, `;` when
/// whitespace or the end follows (so `ce.toml` and `a.rs` stay whole)
/// and after any full-width `。！？；`. The prose conjunction is read
/// per sentence — the fourth self-replay round bound a name mentioned
/// 3,000 characters away from the mark on one 5,000-character line.
pub fn sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut it = text.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let end = i + c.len_utf8();
        let next = it.peek().map(|(_, n)| *n);
        let cut = matches!(c, '。' | '！' | '？' | '；')
            || (matches!(c, '.' | '!' | '?' | ';') && next.is_none_or(char::is_whitespace));
        if cut {
            out.push(&text[start..end]);
            start = end;
        }
    }
    out.push(&text[start..]);
    out.into_iter()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

/// The retrospective marks a prose sentence carries: every English
/// phrase at word boundaries, every Chinese one — the count the wire
/// carries, which the core's conjunction reads against its floor.
/// Phrases may overlap (`no longer` inside `is no longer needed`) and
/// both count: the number is the floor's input, not a tally.
pub fn marks(text: &str) -> usize {
    let lower = text.to_lowercase();
    let en: usize = entries(v().marks_en).map(|m| phrase_count(&lower, m)).sum();
    let zh: usize = entries(v().marks_zh).map(|m| text.matches(m).count()).sum();
    en + zh
}

/// Occurrences of `needle` (ASCII) in `hay` at word boundaries —
/// `previously` must not match inside a `previously_seen` identifier.
/// Each occurrence is tried; the needle starts with an ASCII byte, so
/// `start + 1` is always a char boundary.
fn phrase_count(hay: &str, needle: &str) -> usize {
    let (mut from, mut hits) = (0, 0);
    while let Some(pos) = hay[from..].find(needle) {
        let (start, end) = (from + pos, from + pos + needle.len());
        let clean = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '_');
        if clean(hay[..start].chars().next_back()) && clean(hay[end..].chars().next()) {
            hits += 1;
        }
        from = start + 1;
    }
    hits
}

#[cfg(test)]
#[path = "../../tests/unit/tombstone/frames.rs"]
mod tests;
