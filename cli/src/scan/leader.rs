//! A comment line's leader (plan v2.36 step 4 follow-up): what a line of
//! a comment or docstring opens and closes with that is no part of the
//! sentence it carries. The tokens are the language's own — `[scan]`
//! `comment_leaders` (spec.rs, the core's table: `(role, token)` rows
//! for line tokens, block openers and closers, inner decoration) — and
//! this is their one reader: the
//! tombstone prose surface (tombstone/surfaces.rs) joins a comment's
//! lines by their bodies, so `used` on one `///` line and `to` on the
//! next are the mark `used to`, not `used /// to`.

use super::lang::Lang;
use super::spec::spec;

/// The tokens of one role in `lang`'s leader rows.
fn tokens(lang: Lang, role: &str) -> impl Iterator<Item = &'static str> {
    let rows = spec(lang).comment_leaders.iter();
    rows.filter(move |(r, t)| *r == role && !t.is_empty())
        .map(|(_, t)| *t)
}

/// The longest token of `role` that `text` opens with (or, `end`, ends
/// with).
fn token(lang: Lang, role: &str, text: &str, end: bool) -> Option<&'static str> {
    tokens(lang, role)
        .filter(|t| {
            if end {
                text.ends_with(t)
            } else {
                text.starts_with(t)
            }
        })
        .max_by_key(|t| t.len())
}

/// The body of one line of a comment (`comment`) or docstring: leading
/// whitespace dropped; then a block opener, else (a comment line only) a
/// line-comment token and any more of its first char (`////`, `##`,
/// `---`), else an inner decoration not opening a closer (` * text`);
/// then a closer at the line's end; whitespace trimmed both sides.
pub fn body(lang: Lang, line: &str, comment: bool) -> &str {
    let mut rest = line.trim_start();
    let closing = token(lang, "close", rest, false).is_some();
    if let Some(open) = token(lang, "open", rest, false) {
        rest = &rest[open.len()..];
    } else if let (true, Some(t)) = (comment, token(lang, "line", rest, false)) {
        let more = t.chars().next().unwrap_or(' ');
        rest = rest[t.len()..].trim_start_matches(more);
    } else if let (false, Some(inner)) = (closing, token(lang, "inner", rest, false)) {
        rest = &rest[inner.len()..];
    }
    let mut rest = rest.trim_end();
    if let Some(c) = token(lang, "close", rest, true) {
        rest = rest[..rest.len() - c.len()].trim_end();
    }
    rest.trim_start()
}

#[cfg(test)]
#[path = "../../tests/unit/scan/leader.rs"]
mod tests;
