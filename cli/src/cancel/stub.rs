//! The two syntax tables kind 4 reads (plan v2.36 step 5; the rows are
//! the core's, each language's `[cancel]` table, documented at the data
//! in CE.Lang.Python.Flow `cancel`): which statement is a stub, and
//! which signature a contract fixes. CST facts only.

use super::spec::CancelSpec;
use crate::scan::lang::Lang;
use tree_sitter::Node;

/// A stub statement's class, by the row that matched it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// `pass`, `...`, an empty block.
    Empty,
    /// A bare return or a return of the null literal.
    Silent,
    /// A "not implemented" raiser.
    Raiser,
    /// The near miss: a constant returned.
    Const,
}

impl Class {
    fn of(word: &str) -> Option<Class> {
        match word {
            "empty" => Some(Class::Empty),
            "silent" => Some(Class::Silent),
            "raiser" => Some(Class::Raiser),
            "const" => Some(Class::Const),
            _ => None,
        }
    }

    /// The class counts as a stub (the near miss does not).
    pub fn is_stub(self) -> bool {
        self != Class::Const
    }
}

/// The class of the statement whose node spans `bytes`, by the first
/// row any node of that exact span matches (the lowering keeps a
/// statement's node, its wrapper already unwrapped, and a node and its
/// only token share one span).
pub fn class(
    root: Node<'_>,
    bytes: (usize, usize),
    src: &[u8],
    table: &CancelSpec,
) -> Option<Class> {
    let span = same_span(root, bytes);
    table
        .stub_statements
        .iter()
        .find_map(|(class, kind, operand, head)| {
            let hit = span
                .iter()
                .any(|n| n.kind() == kind && operand_fits(*n, operand) && head_fits(*n, head, src));
            if hit { Class::of(class) } else { None }
        })
}

/// Every node spanning exactly `bytes`, deepest first.
pub(super) fn same_span(root: Node<'_>, (start, end): (usize, usize)) -> Vec<Node<'_>> {
    let mut out = Vec::new();
    let mut at = root.descendant_for_byte_range(start, end);
    while let Some(n) = at.filter(|n| (n.start_byte(), n.end_byte()) == (start, end)) {
        out.push(n);
        at = n.parent();
    }
    out
}

/// The operand: '' any, '-' no named child, else a chain of steps: a
/// kind is the only named child of the last; `*a|b` (the last step) is
/// one or more named children, every one of a listed kind.
fn operand_fits(node: Node<'_>, operand: &str) -> bool {
    match operand {
        "" => true,
        "-" => named(node).is_empty(),
        chain => {
            let mut at = node;
            chain
                .split('/')
                .all(|step| match (step.strip_prefix('*'), &named(at)[..]) {
                    (Some(kinds), all) => {
                        !all.is_empty()
                            && all.iter().all(|n| kinds.split('|').any(|k| k == n.kind()))
                    }
                    (None, [only]) if only.kind() == step => {
                        at = *only;
                        true
                    }
                    _ => false,
                })
        }
    }
}

fn named(node: Node<'_>) -> Vec<Node<'_>> {
    crate::scan::ast::named_children(node)
        .into_iter()
        .filter(|c| !c.is_extra())
        .collect()
}

/// The head: '' any; else the node's text, whitespace folded, up to its
/// first bracket or semicolon — or the whole folded text for a head
/// that ends in ')'.
fn head_fits(node: Node<'_>, head: &str, src: &[u8]) -> bool {
    if head.is_empty() {
        return true;
    }
    let text = crate::scan::ast::text(node, src);
    let folded = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if head.ends_with(')') {
        return folded == head;
    }
    let cut = folded.find(['(', '[', '{', ';']).unwrap_or(folded.len());
    folded[..cut].trim_end() == head
}

/// Whether a contract the syntax shows fixes `unit`'s signature: a
/// `fixed_signature` row's holder on the unit's ancestor-or-self chain
/// below the next enclosing unit.
pub fn fixed(unit: Node<'_>, src: &[u8], lang: Lang, table: &CancelSpec) -> bool {
    let scan = crate::scan::spec::spec(lang);
    let chain = std::iter::once(unit).chain(
        crate::scan::ast::ancestors(unit).take_while(|a| !scan.fn_kinds.contains(&a.kind())),
    );
    let chain: Vec<Node<'_>> = chain.collect();
    table.fixed_signature.iter().any(|(holder, pos, word)| {
        chain
            .iter()
            .filter(|h| h.kind() == holder)
            .any(|h| holds(*h, pos, word, src, scan.comment_kinds))
    })
}

/// A holder shows the word: at the position (a node spelling it, or any
/// node for an empty word), or as a direct child token (position '').
fn holds(holder: Node<'_>, pos: &str, word: &str, src: &[u8], comments: &[&str]) -> bool {
    if pos.is_empty() {
        return crate::scan::ast::has_child(holder, &[word]);
    }
    let found = crate::flow::at::at(holder, pos, &[], comments);
    found
        .iter()
        .any(|n| word.is_empty() || spelled(*n, src) == word)
}

/// A marker's word: its text less a leading `@`, cut before any `(`,
/// its last `.` or `::` segment.
fn spelled<'s>(node: Node<'_>, src: &'s [u8]) -> &'s str {
    let text = crate::scan::ast::text(node, src).trim();
    let text = text.strip_prefix('@').unwrap_or(text);
    let text = text.split('(').next().unwrap_or("").trim();
    text.rsplit(['.', ':']).next().unwrap_or("")
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/rows.rs"]
mod tests;
