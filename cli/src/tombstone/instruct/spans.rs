//! A sentence as the instruction reading sees it (booklet §4.3): its
//! words (frames::spanned), its ITEMS — the quoted spans and the
//! identifier runs, each bound whole — and which item each word lies in.
//! A word inside an item is not free: it opens no frame (`delete_user`
//! opens no remove frame, nor does a frame word inside quotes).

use crate::tombstone::frames::{Word, spanned};
use crate::tombstone::vocab::{entries, v};
use std::ops::Range;

/// A sentence's words with their byte ranges (frames::spanned).
pub type Spanned = Vec<(Word, Range<usize>)>;

/// A candidate's shape. `Shed`: an alternative reading of a remove
/// form's own wide phrase with a trailing function word shed
/// (place::what), admitted only as a declared name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Quoted,
    Ident,
    Plain,
    Shed,
}

/// One candidate: its canonical spelling, shape and frame kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub text: String,
    pub shape: Shape,
    pub kind: u8,
}

/// One item: its byte range (quotes included), its body and its shape
/// (Quoted or Ident).
pub struct Item<'a> {
    pub range: Range<usize>,
    pub body: &'a str,
    pub shape: Shape,
}

/// One sentence read: the text, the words, the items in text order, and
/// per word the index of the item it lies in.
pub struct Sentence<'a> {
    pub text: &'a str,
    pub w: Spanned,
    pub items: Vec<Item<'a>>,
    pub owner: Vec<Option<usize>>,
}

impl<'a> Sentence<'a> {
    pub fn new(text: &'a str) -> Self {
        let w = spanned(text);
        let items = items(text);
        let owner = w
            .iter()
            .map(|(_, r)| {
                items
                    .iter()
                    .position(|it| it.range.start <= r.start && r.end <= it.range.end)
            })
            .collect();
        Sentence {
            text,
            w,
            items,
            owner,
        }
    }
}

/// The items of a sentence in text order: every quoted span, and every
/// identifier run outside them — a maximal run of `part` chars, trimmed
/// of leading and trailing `.` and `:`, that is identifier-shaped.
fn items(s: &str) -> Vec<Item<'_>> {
    let mut out: Vec<Item> = quoted(s)
        .into_iter()
        .map(|(range, body)| Item {
            range,
            body,
            shape: Shape::Quoted,
        })
        .collect();
    let quotes: Vec<Range<usize>> = out.iter().map(|q| q.range.clone()).collect();
    let mut start = None;
    for (k, c) in s.char_indices().chain([(s.len(), ' ')]) {
        let inside = part(c) && !quotes.iter().any(|q| q.contains(&k));
        match (inside, start) {
            (true, None) => start = Some(k),
            (false, Some(a)) => {
                start = None;
                out.extend(ident_run(s, a..k));
            }
            _ => {}
        }
    }
    out.sort_by_key(|it| it.range.start);
    out
}

/// The run `r` trimmed of `.` and `:`, as an item when identifier-shaped.
fn ident_run(s: &str, r: Range<usize>) -> Option<Item<'_>> {
    let raw = &s[r.clone()];
    let body = raw.trim_matches(['.', ':']);
    let at = r.start + (raw.len() - raw.trim_start_matches(['.', ':']).len());
    ident_shaped(body).then(|| Item {
        range: at..at + body.len(),
        body,
        shape: Shape::Ident,
    })
}

/// The chars of an identifier run.
fn part(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '.')
}

/// Identifier-shaped: holds `_`, a camel rise, `::`, or a `.` between
/// two letters or digits.
fn ident_shaped(t: &str) -> bool {
    let c: Vec<char> = t.chars().collect();
    let rise = |p: &[char]| {
        (p[0].is_ascii_lowercase() || p[0].is_ascii_digit()) && p[1].is_ascii_uppercase()
    };
    let dot = |p: &[char]| p[0].is_alphanumeric() && p[1] == '.' && p[2].is_alphanumeric();
    t.contains('_') || t.contains("::") || c.windows(2).any(rise) || c.windows(3).any(dot)
}

/// Every quoted span of a sentence: its byte range, quotes included,
/// and its body. A quote char opens its pair's span (the close char at the
/// same position of `quote_close`); a quote that is its own close (`"`
/// `'` `` ` ``) opens only when no letter or digit stands before it, so
/// the apostrophe of `don't` opens nothing. An unclosed quote binds
/// nothing.
fn quoted(s: &str) -> Vec<(Range<usize>, &str)> {
    let (opens, closes) = (v().quote_open, v().quote_close);
    let mut out = Vec::new();
    let mut from = 0;
    while let Some((at, q)) = s[from..]
        .char_indices()
        .map(|(k, c)| (from + k, c))
        .find_map(|(k, c)| {
            let q = opens.iter().position(|o| *o == c)?;
            let glued = s[..k]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric);
            (closes[q] != c || !glued).then_some((k, q))
        })
    {
        let body = at + opens[q].len_utf8();
        match s[body..].find(closes[q]) {
            Some(len) => {
                from = body + len + closes[q].len_utf8();
                out.push((at..from, &s[body..body + len]));
            }
            None => from = body,
        }
    }
    out
}

/// A wide phrase without its leading `zh_lead` and trailing `zh_tail`
/// particles (`把东坡肉` → `东坡肉`), each stripped while one matches.
pub(super) fn stripped(rest: &str) -> String {
    let mut s = rest;
    while let Some(x) = entries(v().zh_lead).find_map(|p| s.strip_prefix(p)) {
        s = x;
    }
    while let Some(x) = entries(v().zh_tail).find_map(|p| s.strip_suffix(p)) {
        s = x;
    }
    s.to_string()
}

/// A wide run ending with the object marker (`然后把`): what a remove
/// verb after it takes stands between the two.
pub(super) fn objected(run: &str) -> bool {
    entries(v().zh_object).any(|o| run.ends_with(o))
}
