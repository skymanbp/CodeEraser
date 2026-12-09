//! Kind 3 `inverse`, way (a) (plan v2.36 step 6; design booklet
//! docs/reference/residue-track.md §5): one expression's flattened
//! chain of `+` and `-` (the cancel table's `additive`) holds a term
//! once added and once subtracted, the two texts equal after whitespace
//! folding. Such a term is read only when it holds a name leaf (ruling
//! C1: a literal has no identity, near miss `literal_term`) and holds no
//! call (ruling C2: two calls are two evaluations, near miss
//! `call_term`); a chain under an operand the language never evaluates
//! is not read (ruling C3, near miss `unevaluated`), nor one at, holding
//! or under a parse error on the after side (ruling C6, `unparsed`); a
//! chain of exactly the two cancelling halves is an expression for zero
//! or NaN, not a term added among others and taken back, and is not read
//! (ruling L1, `bare_difference`).
//! Novel by count over the whole file (ruling A2 of step 6): as many
//! rows as the after file holds more chains cancelling the same folded
//! term than the before file, placed on the chains with a half on an
//! ADDED line first (Ctx::surplus_rows). Multiplication and division are
//! not read (CE.Lang.CancelShapes says why). Way (c) is
//! crate::cancel::undone.

use super::commented::fold;
use super::ctx::{Ctx, Side, broken};
use super::{Measured, Row};
use crate::scan::ast::{children, text};
use tree_sitter::Node;

/// Kind 3's code (CE.Cancel.Cost).
pub const KIND: u8 = 3;

/// One read chain: (folded term, the chain's line, plus half, minus half).
type Read<'t> = (String, usize, Node<'t>, Node<'t>);

/// Way (a)'s rows of one pair.
pub fn rows(ctx: &Ctx<'_>, near: &mut Measured) -> Vec<Row> {
    let mut discard = Measured::default();
    let before = read(ctx, &ctx.before, false, &mut discard)
        .into_iter()
        .map(|r| r.0)
        .collect();
    let after = read(ctx, &ctx.after, true, near);
    ctx.surplus_rows(before, after, 0)
}

/// Every read chain of one side; the chains passed over are counted in
/// `near`. A broken chain is passed over on the after side only: the
/// before side's chains count as held whatever their parse.
fn read<'t>(ctx: &Ctx<'_>, side: &Side<'t>, after: bool, near: &mut Measured) -> Vec<Read<'t>> {
    let mut out = Vec::new();
    for chain in chains(side.root, side.src, ctx) {
        let pairs = cancelling(&chain, side.src);
        let Some(&(p0, _)) = pairs.first() else {
            continue;
        };
        let root = chain.0;
        if under(root, &ctx.table.unevaluated) {
            near.unevaluated += 1;
            continue;
        }
        if after && broken(root) {
            near.unparsed += 1;
            continue;
        }
        if chain.1.len() <= 2 {
            near.bare_difference += 1;
            continue;
        }
        let names = |n: Node<'_>| holds(n, &ctx.table.name_leaves, true);
        let calls = |n: Node<'_>| holds(n, &ctx.table.call_nodes, false);
        match pairs.iter().find(|(p, _)| names(*p) && !calls(*p)) {
            Some(&(p, m)) => {
                out.push((fold(text(p, side.src)), root.start_position().row, p, m));
            }
            None if !names(p0) => near.literal_term += 1,
            None => near.call_term += 1,
        }
    }
    out
}

/// Some ancestor of `node` is one of `kinds`.
fn under(node: Node<'_>, kinds: &[String]) -> bool {
    std::iter::successors(node.parent(), |n| n.parent())
        .any(|n| kinds.iter().any(|k| k == n.kind()))
}

/// `node` or a node under it is one of `kinds` (a leaf only, when
/// `leaf`).
fn holds(node: Node<'_>, kinds: &[String], leaf: bool) -> bool {
    let mut stack = vec![node];
    while let Some(n) = stack.pop() {
        if (!leaf || n.child_count() == 0) && kinds.iter().any(|k| k == n.kind()) {
            return true;
        }
        stack.extend(children(n));
    }
    false
}

/// One term of a chain and whether it is added.
type Term<'t> = (Node<'t>, bool);

/// Every chain under `root`: its root node, then its terms in order.
fn chains<'t>(root: Node<'t>, src: &[u8], ctx: &Ctx<'_>) -> Vec<(Node<'t>, Vec<Term<'t>>)> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        stack.extend(children(node));
        if sign(node, src, ctx).is_some() && !inner(node, src, ctx) {
            let mut terms = Vec::new();
            flatten(node, true, src, ctx, &mut terms);
            out.push((node, terms));
        }
    }
    out
}

/// The node is a `+` / `-` link of a table row: Some(true) for `+`.
fn sign(node: Node<'_>, src: &[u8], ctx: &Ctx<'_>) -> Option<bool> {
    let op = text(node.child_by_field_name("operator")?, src);
    let row = ctx.table.additive.iter().find(|r| r.0 == node.kind())?;
    if op == row.3 {
        Some(true)
    } else if op == row.4 {
        Some(false)
    } else {
        None
    }
}

/// The node is the left operand of a link of the same chain.
fn inner(node: Node<'_>, src: &[u8], ctx: &Ctx<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    let left = ctx
        .table
        .additive
        .iter()
        .find(|r| r.0 == parent.kind())
        .map(|r| r.1.as_str());
    sign(parent, src, ctx).is_some()
        && left.and_then(|f| parent.child_by_field_name(f)) == Some(node)
}

/// The terms of a link, left operands flattened, each with its sign.
fn flatten<'t>(node: Node<'t>, plus: bool, src: &[u8], ctx: &Ctx<'_>, out: &mut Vec<Term<'t>>) {
    let Some(op) = sign(node, src, ctx) else {
        out.push((node, plus));
        return;
    };
    let Some(row) = ctx.table.additive.iter().find(|r| r.0 == node.kind()) else {
        return;
    };
    if let (Some(l), Some(r)) = (
        node.child_by_field_name(&row.1),
        node.child_by_field_name(&row.2),
    ) {
        flatten(l, true, src, ctx, out);
        out.push((r, op));
    }
}

/// Every (added, subtracted) pair of terms the chain holds with equal
/// folded texts, in term order.
fn cancelling<'t>((_, terms): &(Node<'t>, Vec<Term<'t>>), src: &[u8]) -> Vec<(Node<'t>, Node<'t>)> {
    let folded: Vec<String> = terms.iter().map(|&(n, _)| fold(text(n, src))).collect();
    let mut out = Vec::new();
    for (i, &(n, plus)) in terms.iter().enumerate() {
        let partner = (0..terms.len()).find(|&j| terms[j].1 != plus && folded[j] == folded[i]);
        if let (true, Some(j)) = (plus, partner) {
            out.push((n, terms[j].0));
        }
    }
    out
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/inverse.rs"]
mod tests;
