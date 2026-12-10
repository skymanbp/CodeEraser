//! The cancel family's measuring side (plan v2.36 step 5; design booklet
//! docs/reference/residue-track.md §5): code a change left in place but
//! disabled. Both sides of one file are parsed; each kind's definition
//! reads CST facts and sends one row per candidate, `[kind, tokens, old,
//! new, extra]`; which rows are sites, the per-kind counts and the
//! budget are the core's (CE.Cancel, wire.rs). Kinds 0 `commented`
//! (commented.rs) and 4 `shell` (shell.rs, params.rs), plan v2.36 step 5;
//! 1 `switched` (switched.rs), 2 `overridden` (overridden.rs) and 3
//! `inverse` (inverse.rs, undone.rs), step 6. The hook legs read it
//! through leg.rs, each kind at its tier (plan v2.36 step 7: the
//! core's factory value unless declared); a kind that is off is not
//! measured (`On`).

mod arity;
pub mod commented;
mod cond;
mod ctx;
pub mod delta;
pub mod flowed;
pub(crate) mod inverse;
pub mod leg;
pub mod lines;
mod on;
pub(crate) mod overridden;
mod pairing;
pub mod params;
mod redefined;
pub mod shell;
pub mod spec;
pub mod stub;
pub(crate) mod switched;
mod undone;
pub mod wire;

use crate::flow::lower::Lowered;
use crate::flow_report::Placed;
use crate::scan::lang::Lang;
pub use on::On;

/// The kind codes (CE.Cancel.Cost); kinds 1-3's codes are their
/// modules' `KIND` (switched.rs, overridden.rs, inverse.rs).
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
    /// Kinds 1-3: every kept line the row reads was kept only as a
    /// re-indented line (crate::cancel::delta; the instrument's cell).
    pub reindented: bool,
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
/// reading (`unparsed`, 0 or 1 per pair). Kinds 1-3's near misses: new
/// literal guards over added code only, false guards whose false the
/// before conditional already carried (`guard_carried`), new unreachable
/// runs over added code only, runs not just after a jump statement where
/// a call may be a jumping macro (`run_indirect`), new dead stores no added write took over, same-key units
/// added before a kept definition in its list, later same-key
/// definitions where one of the two is decorated, cancelling sums whose
/// term holds no name (`literal_term`) or holds a call (`call_term`) or
/// that stand under an operand never evaluated (`unevaluated`), inverse
/// pairs whose partner is not the next statement (`pair_apart`); and the
/// pairs whose flow judgment was not available (`flow_unread`, with the
/// first reason): ways (u) and (d) measured nothing there; earlier
/// definitions used before the name is bound again (`redefined_used`)
/// and stores the before side already found unread (`store_unread`); sums of
/// exactly the cancelling pair (`bare_difference`), hollow constructors
/// (`constructor`), statement-free bodies holding a comment that is no
/// kind-0 candidate (`explained`) and raiser stubs the before body
/// already held (`raiser_kept`). A kind 1-3
/// candidate at, holding or under a parse error counts in `unparsed`.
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
    pub guard_added: usize,
    pub guard_carried: usize,
    pub run_added: usize,
    pub run_indirect: usize,
    pub store_alone: usize,
    pub redefined_before: usize,
    pub redefined_used: usize,
    pub store_unread: usize,
    pub decorated: usize,
    pub literal_term: usize,
    pub call_term: usize,
    pub unevaluated: usize,
    pub pair_apart: usize,
    pub bare_difference: usize,
    pub constructor: usize,
    pub explained: usize,
    pub raiser_kept: usize,
    pub flow_unread: usize,
    pub flow_why: Option<String>,
}

/// Kind 0 reads every judged language that parses and is no document
/// language (Markdown, HTML: a document's comment holds prose, not code
/// a change disabled).
pub fn commented_reads(lang: Lang) -> bool {
    lang.grammar().is_some() && !lang.document() && Lang::judged_mask() & (1 << lang as i64) != 0
}

/// Kinds 1-4 read the languages whose flow findings are judged.
pub fn shell_reads(lang: Lang) -> bool {
    crate::flow::judged_mask() & (1 << lang as i64) != 0
}

/// Why ways (u) and (d) measured nothing when no flow judgment was
/// asked for (a caller with no core link).
pub const FLOW_NOT_ASKED: &str = "flow judgment not asked";

/// Every kind over one file's two sides, the flow judgment not asked:
/// ways (u) and (d) measure nothing and the pair counts in `flow_unread`.
pub fn measure(before: &str, after: &str, lang: Lang) -> Measured {
    measure_with(before, after, lang, &mut |_| Err(FLOW_NOT_ASKED.to_owned()))
}

/// One side's flow findings, placed through the lowering it is given
/// (the core's judgment, asked by the caller over its own link).
pub type Judge<'j> = dyn FnMut(&Lowered) -> Result<Vec<Placed>, String> + 'j;

/// Every kind over one file's two sides (measure_on with On::ALL).
pub fn measure_with(before: &str, after: &str, lang: Lang, judge: &mut Judge<'_>) -> Measured {
    measure_on(before, after, lang, judge, On::ALL)
}

/// The kinds `on` over one file's two sides: each side parsed and,
/// when a kind past 0 is on, lowered once; the flow judgment asked
/// once per side only when kind 1 or 2 is on, the before side first
/// (only when the after side has a unit), and shared by ways (u) and
/// (d). A side that does not parse measures nothing.
pub fn measure_on(
    before: &str,
    after: &str,
    lang: Lang,
    judge: &mut Judge<'_>,
    on: On,
) -> Measured {
    let mut out = Measured::default();
    let parse = |text: &str| crate::scan::ast::parse_lang(text, lang);
    let (Some(tb), Some(ta)) = (parse(before), parse(after)) else {
        return out;
    };
    let lower = |tree, text| {
        (on.lowered() && shell_reads(lang))
            .then(|| crate::flow::lower::lower_tree(tree, text, lang))
            .flatten()
    };
    let (lb, la) = (lower(&tb, before), lower(&ta, after));
    let flow = match (&lb, &la) {
        (Some(b), Some(a)) if on.flowed() && !a.units.is_empty() => {
            Some(judge(b).and_then(|before| {
                Ok(flowed::Findings {
                    before,
                    after: judge(a)?,
                })
            }))
        }
        _ => None,
    };
    let units = |tree, text, lowered: Option<Lowered>| {
        lowered.map(|l| shell::Units::lowered(tree, text, lang, l))
    };
    let sides = Sides {
        before: (before, &tb, units(&tb, before, lb)),
        after: (after, &ta, units(&ta, after, la)),
    };
    sides.measure(lang, flow, on, &mut out);
    out.rows.retain(|r| on.has(r.kind));
    // `unparsed` counts pairs: a line or any number of units dropped
    out.unparsed = out.unparsed.min(1);
    out
}

/// Both parsed sides: text, tree, units over the side's one lowering.
struct Sides<'t> {
    before: (&'t str, &'t tree_sitter::Tree, Option<shell::Units<'t>>),
    after: (&'t str, &'t tree_sitter::Tree, Option<shell::Units<'t>>),
}

impl Sides<'_> {
    fn measure(
        &self,
        lang: Lang,
        flow: Option<Result<flowed::Findings, String>>,
        on: On,
        out: &mut Measured,
    ) {
        if !commented_reads(lang) {
            return;
        }
        let ((bt, btree, bu), (at, atree, au)) = (&self.before, &self.after);
        let b = commented::Side::new(bt, btree.root_node(), lang);
        let a = commented::Side::new(at, atree.root_node(), lang);
        out.unparsed += usize::from(b.roles.dropped() || a.roles.dropped());
        let delta = delta::Delta::of(bt, at);
        // kind 0's rows only when kind 0 or 4 reads them (way (h)
        // reads kind 0's candidates); kinds 1-3 run under their own bits
        match &delta {
            Some(d) if on.has(KIND_COMMENTED) || on.has(KIND_SHELL) => {
                let rows = commented::rows(&b, &a, lang, d, out);
                out.rows.extend(rows);
            }
            Some(_) => {}
            None => out.degraded += 1,
        }
        let (Some(bu), Some(au)) = (bu, au) else {
            return;
        };
        // after kind 0: way (h) reads kind 0's candidates in `out.rows`
        if on.has(KIND_SHELL) {
            let rows = shell::rows(bu, au, lang, out);
            out.rows.extend(rows);
        }
        let (Some(delta), Some(table)) = (&delta, spec::spec(lang)) else {
            return;
        };
        let findings = flowed::read(flow, out);
        let c = ctx::Ctx {
            lang,
            table,
            delta,
            before: ctx::Side::new(bt, btree, &b.roles, bu),
            after: ctx::Side::new(at, atree, &a.roles, au),
            flow: findings.as_ref(),
        };
        let rows = steps(&c, on, out);
        out.rows.extend(rows);
    }
}

/// Kinds 1-3's rows of one pair, in kind order, each kind only when on.
fn steps(c: &ctx::Ctx<'_>, on: On, out: &mut Measured) -> Vec<Row> {
    let mut rows = Vec::new();
    if on.has(switched::KIND) {
        rows.extend(switched::rows(c, out));
    }
    if on.has(overridden::KIND) {
        rows.extend(overridden::rows(c, out));
        rows.extend(redefined::rows(c, out));
    }
    if on.has(inverse::KIND) {
        rows.extend(inverse::rows(c, out));
        rows.extend(undone::rows(c, out));
    }
    rows
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/table.rs"]
pub(crate) mod table;
