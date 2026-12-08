//! The cancel family's measuring side (plan v2.36 step 5; design booklet
//! docs/reference/residue-track.md §5): code a change left in place but
//! disabled. Both sides of one file are parsed; each kind's definition
//! reads CST facts and sends one row per candidate, `[kind, tokens, old,
//! new, extra]`; which rows are sites, the per-kind counts and the
//! budget are the core's (CE.Cancel, wire.rs). This step measures kinds
//! 0 `commented` (commented.rs) and 4 `shell` (shell.rs, params.rs); the
//! hook legs read it through leg.rs, off unless `[cancel] tier` is
//! declared.

mod arity;
pub mod commented;
pub mod leg;
pub mod lines;
mod pairing;
pub mod params;
pub mod shell;
pub mod spec;
pub mod stub;
pub mod wire;

use crate::scan::lang::Lang;

/// The kind codes (CE.Cancel.Cost).
pub const KIND_COMMENTED: u8 = 0;
pub const KIND_SHELL: u8 = 4;

/// Kind 4's extra bits (CE.Cancel.Cost): a fixed signature, a parameter
/// row, a raiser stub.
pub const BIT_FIXED: u32 = 0;
pub const BIT_PARAM: u32 = 1;
pub const BIT_RAISER: u32 = 2;

/// One candidate: the wire row, then for the faces and never the wire
/// the after-side line it starts on (1-based) and, for a hollowed body,
/// the class of its one stub (None: no statement left, or another
/// shape of row).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub kind: u8,
    pub tokens: u32,
    pub old: u32,
    pub new: u32,
    pub extra: u32,
    pub line: usize,
    pub stub: Option<stub::Class>,
}

impl Row {
    fn new(kind: u8, line: usize) -> Row {
        Row {
            kind,
            line,
            ..Row::default()
        }
    }
}

/// One file pair's measurement: the candidates, and what was read and
/// not sent — pairs whose diff was bounded, leader matches in another
/// hunk, bodies that became one returned constant, underscore renames
/// of parameters never read, hollow units that arrived under another
/// arity beside a live namesake (arity.rs: their after-side lines), units
/// collapsed to one plain statement from three or more (each one's
/// before tokens: the instrument buckets them, so no floor is copied
/// here), and whether a parse error took a line or a unit out of the
/// reading (`unparsed`, 0 or 1 per pair).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Measured {
    pub rows: Vec<Row>,
    pub degraded: usize,
    pub far: usize,
    pub consts: usize,
    pub unread: usize,
    pub rearity: Vec<usize>,
    pub collapsed: Vec<u32>,
    pub unparsed: usize,
}

/// Kind 0 reads every judged language that parses and is no document
/// language (Markdown, HTML: a document's comment holds prose, not code
/// a change disabled).
pub fn commented_reads(lang: Lang) -> bool {
    lang.grammar().is_some() && !lang.document() && Lang::judged_mask() & (1 << lang as i64) != 0
}

/// Kind 4 reads the languages whose flow findings are judged.
pub fn shell_reads(lang: Lang) -> bool {
    crate::flow::judged_mask() & (1 << lang as i64) != 0
}

/// Both kinds over one file's two sides. A side that does not parse
/// measures nothing.
pub fn measure(before: &str, after: &str, lang: Lang) -> Measured {
    let mut out = Measured::default();
    let parse = |text: &str| crate::scan::ast::parse_lang(text, lang);
    let (Some(tb), Some(ta)) = (parse(before), parse(after)) else {
        return out;
    };
    if commented_reads(lang) {
        let b = commented::Side::new(before, tb.root_node(), lang);
        let a = commented::Side::new(after, ta.root_node(), lang);
        out.unparsed += usize::from(b.roles.dropped() || a.roles.dropped());
        let rows = commented::rows(&b, &a, lang, &mut out);
        out.rows.extend(rows);
    }
    if shell_reads(lang)
        && let (Some(b), Some(a)) = (
            shell::Units::of(&tb, before, lang),
            shell::Units::of(&ta, after, lang),
        )
    {
        let rows = shell::rows(&b, &a, lang, &mut out);
        out.rows.extend(rows);
    }
    // `unparsed` counts pairs: a line or any number of units dropped
    out.unparsed = out.unparsed.min(1);
    out
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/table.rs"]
pub(crate) mod table;
