//! Kind 4 `shell` (plan v2.36 step 5; design booklet
//! docs/reference/residue-track.md §5): a unit kept its signature and
//! lost what it did. Units are the named ones flow reads, paired before
//! to after by key and container chain (pairing.rs); a unit with a
//! parse error inside it on either side is skipped (counted
//! `unparsed`);
//! a body's statements are flow's lowering's top-level statements
//! (comments are none, an inert string is dropped here), its parameters
//! and reads flow's variable and access rows. No second reader of units
//! or statements.
//! - (h) hollowed body: after, zero statements or one stub; before,
//!   neither. A body that became one returned constant is the near miss
//!   `const`.
//! - (p) underscore parameter: crate::cancel::params.

use super::spec::CancelSpec;
use super::stub::{self, Class};
use super::{KIND_SHELL, Measured, Row};
use crate::flow::lower::Unit;
use crate::scan::lang::Lang;
use tree_sitter::Node;

/// One side's units: each extracted unit with its key, anchor, node and
/// lowered tables (None = flow left it unlowered).
pub struct Units<'t> {
    pub src: &'t [u8],
    pub root: Node<'t>,
    pub units: Vec<View<'t>>,
}

pub struct View<'t> {
    pub key: String,
    /// The unit has a name of its own (functions::ANONYMOUS otherwise).
    pub named: bool,
    pub anchor: String,
    pub node: Node<'t>,
    pub start_line: usize,
    pub lowered: Option<Unit>,
}

impl<'t> Units<'t> {
    /// The units of one parsed side; None when the language has no flow
    /// table.
    pub fn of(tree: &'t tree_sitter::Tree, text: &'t str, lang: Lang) -> Option<Units<'t>> {
        let lowered = crate::flow::lower::lower_tree(tree, text, lang)?;
        let (root, src) = (tree.root_node(), text.as_bytes());
        let found = crate::scan::functions::extract(root, src, crate::scan::spec::spec(lang));
        let spans = found
            .iter()
            .map(|f| {
                (
                    crate::fourclass::units::key(f),
                    f.start_line as i64,
                    f.end_line as i64,
                )
            })
            .collect();
        let anchors = crate::fourclass::anchor::anchored(spans);
        let mut tables: Vec<Option<Unit>> = (0..found.len()).map(|_| None).collect();
        for unit in lowered.units {
            let nth = unit.nth;
            tables[nth] = Some(unit);
        }
        let units = found
            .into_iter()
            .zip(anchors)
            .zip(tables)
            .map(|((f, a), lowered)| View {
                named: f.name != crate::scan::functions::ANONYMOUS,
                key: a.key,
                anchor: a.anchor,
                node: f.node,
                start_line: f.start_line,
                lowered,
            })
            .collect();
        Some(Units { src, root, units })
    }
}

/// The kind-4 rows of one file pair: every pair of units (pairing.rs)
/// whose text changed, both parsed and lowered; a pair with a parse
/// error inside either unit counts toward `unparsed` (measure folds it
/// to the pair).
pub fn rows(before: &Units<'_>, after: &Units<'_>, lang: Lang, near: &mut Measured) -> Vec<Row> {
    let Some(table) = super::spec::spec(lang) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (b, a) in super::pairing::pairs(before, after) {
        let (b, a) = (&before.units[b], &after.units[a]);
        let text =
            |side: &Units<'_>, v: &View<'_>| crate::scan::ast::text(v.node, side.src).to_owned();
        if text(before, b) == text(after, a) {
            continue;
        }
        if b.node.has_error() || a.node.has_error() {
            near.unparsed += 1;
            continue;
        }
        if let (Some(lb), Some(la)) = (&b.lowered, &a.lowered) {
            let pair = Pair {
                before,
                after,
                b,
                a,
                lb,
                la,
                lang,
                table,
            };
            out.extend(pair.hollowed(near));
            out.extend(super::params::rows(&pair, near));
        }
    }
    near.rearity
        .extend(super::arity::rearity(before, after, lang, table));
    out
}

/// One unit's two snapshots, both lowered.
pub struct Pair<'p, 't> {
    pub before: &'p Units<'t>,
    pub after: &'p Units<'t>,
    pub b: &'p View<'t>,
    pub a: &'p View<'t>,
    pub lb: &'p Unit,
    pub la: &'p Unit,
    pub lang: Lang,
    pub table: &'p CancelSpec,
}

impl Pair<'_, '_> {
    /// (h): the after body holds zero statements or one stub, the before
    /// body neither; one returned constant after is the near miss
    /// `const`, and one plain statement after three or more is the near
    /// miss `collapsed` (its before tokens kept for the instrument).
    fn hollowed(&self, near: &mut Measured) -> Option<Row> {
        let before = classes(self.before, self.b, self.lb, self.lang, self.table)?;
        let after = classes(self.after, self.a, self.la, self.lang, self.table)?;
        if hollow(&before) {
            return None;
        }
        let body = self.b.node.child_by_field_name("body")?;
        let tokens = body_tokens(body, self.lang);
        if !hollow(&after) {
            near.consts += usize::from(after[..] == [Some(Class::Const)]);
            if after[..] == [None] && before.len() >= 3 {
                near.collapsed.push(tokens);
            }
            return None;
        }
        let mut row = Row::new(KIND_SHELL, self.a.start_line);
        row.tokens = tokens;
        row.old = before.len() as u32;
        row.new = after.len() as u32;
        row.stub = after.first().copied().flatten();
        if after[..] == [Some(Class::Raiser)] {
            row.extra |= 1 << super::BIT_RAISER;
        }
        Some(row)
    }
}

/// A body's code leaves less its own brackets and separators (the
/// anonymous leaves directly under the body node): what the body held,
/// alike in every grammar.
fn body_tokens(body: Node<'_>, lang: Lang) -> u32 {
    let brackets = crate::scan::ast::children(body)
        .into_iter()
        .filter(|c| c.child_count() == 0 && !c.is_named())
        .count() as u32;
    super::lines::code_leaves(body, lang).saturating_sub(brackets)
}

/// Zero statements, or one stub.
pub(super) fn hollow(classes: &[Option<Class>]) -> bool {
    match classes {
        [] => true,
        [Some(c)] => c.is_stub(),
        _ => false,
    }
}

/// The class of each top-level statement of the unit's body: the
/// lowering's root statements whose node lies inside the body (a
/// synthetic statement stands at a parameter list or the unit), an inert
/// string dropped. None when the unit has no body field.
pub(super) fn classes(
    side: &Units<'_>,
    view: &View<'_>,
    unit: &Unit,
    lang: Lang,
    table: &CancelSpec,
) -> Option<Vec<Option<Class>>> {
    let body = view.node.child_by_field_name("body")?;
    let inside = |&(s, e): &(usize, usize)| body.start_byte() <= s && e <= body.end_byte();
    let roots = unit.stmts.iter().zip(&unit.legend.stmt_bytes);
    let statements = roots
        .filter(|(row, bytes)| row[1] == -1 && inside(bytes))
        .map(|(_, &bytes)| bytes)
        .filter(|&bytes| !inert(side.root, bytes, lang))
        .map(|bytes| stub::class(side.root, bytes, side.src, table))
        .collect();
    Some(statements)
}

/// A root statement whose node is an inert string.
fn inert(root: Node<'_>, bytes: (usize, usize), lang: Lang) -> bool {
    stub::same_span(root, bytes)
        .into_iter()
        .any(|n| super::lines::inert_string(n, lang))
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/shell.rs"]
mod tests;
