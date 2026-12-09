//! Kind 1's literal guards (plan v2.36 step 6; design booklet
//! docs/reference/residue-track.md §5): the conditionals of one side
//! whose condition is literally false, each with the lines its body
//! governs. CST facts read through the cancel table: `guards` names the
//! conditionals, `groups` the wrappers read through, `false_literals`
//! the false conditions and `conjunctions` the chains one false operand
//! at the top level makes false.

use super::spec::CancelSpec;
use crate::scan::ast::{children, text};
use tree_sitter::Node;

/// One literally false guard: the 0-based line its condition starts on
/// and the 0-based lines of what it governs — the statements of the
/// body it guards (a block's own brackets are no statement), never the
/// else branch.
pub struct Guard {
    pub cond_line: usize,
    pub governed: Vec<usize>,
    /// The conditional is, holds or stands under a parse error
    /// (crate::cancel::ctx::broken).
    pub broken: bool,
}

/// Every literally false guard under `root`, in source order.
pub fn guards(root: Node<'_>, src: &[u8], table: &CancelSpec) -> Vec<Guard> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if let Some(row) = table.guards.iter().find(|g| g.0 == node.kind())
            && let Some(g) = guard(node, src, table, row)
        {
            out.push(g);
        }
        stack.extend(children(node).into_iter().rev());
    }
    out.sort_by_key(|g| g.cond_line);
    out
}

/// One conditional, when its condition is literally false.
fn guard(
    node: Node<'_>,
    src: &[u8],
    table: &CancelSpec,
    row: &(String, String, String),
) -> Option<Guard> {
    let (cond, governed) = shape(node, row)?;
    if !is_false(cond, src, table) {
        return None;
    }
    Some(Guard {
        cond_line: cond.start_position().row,
        governed,
        broken: super::ctx::broken(node),
    })
}

/// Ruling J2 of step 6: the innermost conditional under `root`, of the
/// table's conditional kinds, whose governed lines hold `line`, already
/// carries a false literal — as its whole condition, a top-level
/// conjunct, or an argument of a call that is one of those.
pub fn carried(root: Node<'_>, src: &[u8], table: &CancelSpec, line: usize) -> bool {
    let mut best: Option<(usize, Node<'_>)> = None;
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        stack.extend(children(node));
        let Some(row) = table.guards.iter().find(|g| g.0 == node.kind()) else {
            continue;
        };
        let span = node.end_byte() - node.start_byte();
        if let Some((cond, governed)) = shape(node, row)
            && governed.contains(&line)
            && best.is_none_or(|(b, _)| span < b)
        {
            best = Some((span, cond));
        }
    }
    best.is_some_and(|(_, cond)| carries(cond, src, table))
}

/// The condition holds a false literal where ruling J2 looks.
fn carries(cond: Node<'_>, src: &[u8], table: &CancelSpec) -> bool {
    let cond = unwrap(cond, table);
    let mut tops = operands(cond, src, table);
    tops.push(cond);
    is_false(cond, src, table)
        || tops.into_iter().any(|t| {
            let t = unwrap(t, table);
            table.call_nodes.iter().any(|k| k == t.kind())
                && t.child_by_field_name("arguments").is_some_and(|args| {
                    children(args)
                        .into_iter()
                        .filter(|a| a.is_named())
                        .any(|a| {
                            is_false_literal(a, src, table)
                                || children(a)
                                    .into_iter()
                                    .any(|v| is_false_literal(v, src, table))
                        })
                })
        })
}

/// A conditional's condition and the lines its body governs.
fn shape<'t>(
    node: Node<'t>,
    (_, cond_field, body_field): &(String, String, String),
) -> Option<(Node<'t>, Vec<usize>)> {
    let body =
        |c: &Node<'_>| !body_field.is_empty() && Some(*c) == node.child_by_field_name(body_field);
    let cond = if cond_field.is_empty() {
        children(node)
            .into_iter()
            .find(|c| c.is_named() && !body(c))?
    } else {
        node.child_by_field_name(cond_field)?
    };
    let bodies: Vec<Node<'_>> = if body_field.is_empty() {
        let alt = node.child_by_field_name("alternative");
        children(node)
            .into_iter()
            .filter(|c| c.is_named() && *c != cond && Some(*c) != alt)
            .collect()
    } else {
        node.child_by_field_name(body_field).into_iter().collect()
    };
    let mut governed = std::collections::BTreeSet::new();
    for &b in &bodies {
        let inner: Vec<Node<'_>> = children(b).into_iter().filter(|c| c.is_named()).collect();
        for s in if inner.is_empty() { vec![b] } else { inner } {
            leaf_rows(s, &mut governed);
        }
    }
    Some((cond, governed.into_iter().collect()))
}

/// The rows a leaf under `node` starts on.
fn leaf_rows(node: Node<'_>, rows: &mut std::collections::BTreeSet<usize>) {
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        if n.child_count() == 0 {
            rows.insert(n.start_position().row);
        }
        stack.extend(children(n));
    }
}

/// A condition that is a false literal, through any wrappers, or a
/// conjunction with a literally false operand at its top level.
pub fn is_false(node: Node<'_>, src: &[u8], table: &CancelSpec) -> bool {
    let node = unwrap(node, table);
    is_false_literal(node, src, table)
        || operands(node, src, table)
            .iter()
            .any(|&o| is_false_literal(o, src, table))
}

fn is_false_literal(node: Node<'_>, src: &[u8], table: &CancelSpec) -> bool {
    let node = unwrap(node, table);
    table
        .false_literals
        .iter()
        .any(|(kind, spelt)| node.kind() == kind && (spelt.is_empty() || text(node, src) == spelt))
}

/// A wrapper's one named child, repeatedly.
fn unwrap<'t>(mut node: Node<'t>, table: &CancelSpec) -> Node<'t> {
    while table.groups.iter().any(|g| g == node.kind()) {
        let named: Vec<Node<'t>> = children(node)
            .into_iter()
            .filter(|c| c.is_named())
            .collect();
        match named[..] {
            [only] => node = only,
            _ => break,
        }
    }
    node
}

/// The top-level operands of a conjunction chain (empty when the node
/// is no conjunction): the same operator's left operands flattened.
fn operands<'t>(node: Node<'t>, src: &[u8], table: &CancelSpec) -> Vec<Node<'t>> {
    let Some((_, left, right, _)) = conjunction(node, src, table) else {
        return Vec::new();
    };
    let (Some(l), Some(r)) = (
        node.child_by_field_name(left),
        node.child_by_field_name(right),
    ) else {
        return Vec::new();
    };
    let mut out = match conjunction(unwrap(l, table), src, table) {
        Some(_) => operands(unwrap(l, table), src, table),
        None => vec![l],
    };
    out.push(r);
    out
}

/// The conjunction row a node is, by kind and operator.
fn conjunction<'s>(
    node: Node<'_>,
    src: &[u8],
    table: &'s CancelSpec,
) -> Option<&'s (String, String, String, String)> {
    let op = node.child_by_field_name("operator").map(|o| text(o, src));
    table
        .conjunctions
        .iter()
        .find(|(kind, _, _, operator)| node.kind() == kind && op == Some(operator.as_str()))
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/cond.rs"]
mod tests;
