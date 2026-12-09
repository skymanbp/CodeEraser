//! Kind 3 `inverse`, way (c) (plan v2.36 step 6; design booklet
//! docs/reference/residue-track.md §5): in one statement list a
//! statement S1 before a statement S2 undoes it — two calls on the same
//! receiver whose methods are a row of the table's `inverse` (the
//! second carrying the first's arguments, or none, as the row says), or
//! two augmented assignments to the same target, `+=` then `-=` or the
//! reverse, with the same right side. S2 is S1's partner only when it
//! is the next statement after S1, comments aside (ruling C5 of step 6:
//! a statement between may read the state through another path or leave
//! the list); a partner further down is the near miss `pair_apart`. A
//! pair at, holding or under a parse error on the after side is not
//! read (ruling C6, `unparsed`). Novel by count over the whole file
//! (ruling A2 of step 6): as many rows as the after file holds more
//! pairs of the same two texts than the before file, placed on the
//! pairs with a statement on an ADDED line first (Ctx::surplus_rows).

use super::commented::fold;
use super::ctx::{Ctx, broken};
use super::{Measured, Row};
use crate::scan::ast::{children, text};
use tree_sitter::Node;

/// One statement's reading: who it acts on, how, and with what.
#[derive(Clone, PartialEq, Eq)]
struct Act {
    target: String,
    /// The method, or the augmented operator.
    verb: String,
    args: String,
    /// A call carries no arguments.
    bare: bool,
    call: bool,
}

/// Way (c)'s rows of one pair.
pub fn rows(ctx: &Ctx<'_>, near: &mut Measured) -> Vec<Row> {
    let mut discard = Measured::default();
    let key = |a: Node<'_>, b: Node<'_>, src: &[u8]| {
        format!("{}\u{0}{}", fold(text(a, src)), fold(text(b, src)))
    };
    let before = pairs(ctx.before.root, ctx.before.src, ctx, (false, &mut discard))
        .into_iter()
        .map(|(a, b)| key(a, b, ctx.before.src))
        .collect();
    let after = pairs(ctx.after.root, ctx.after.src, ctx, (true, near))
        .into_iter()
        .map(|(a, b)| (key(a, b, ctx.after.src), a.start_position().row, a, b))
        .collect();
    ctx.surplus_rows(before, after, 1)
}

/// Every (S1, S2) pair under `root`, S2 the statement next to S1; a
/// partner further down, and on the after side a broken pair, are
/// counted in `near`.
fn pairs<'t>(
    root: Node<'t>,
    src: &[u8],
    ctx: &Ctx<'_>,
    (after, near): (bool, &mut Measured),
) -> Vec<(Node<'t>, Node<'t>)> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let list: Vec<Node<'t>> = children(node)
            .into_iter()
            .filter(|c| c.is_named())
            .collect();
        stack.extend(list.iter().copied());
        let acts: Vec<Option<Act>> = list.iter().map(|&s| act(s, src, ctx)).collect();
        for (i, first) in acts.iter().enumerate() {
            let Some(first) = first else { continue };
            let Some(j) = (i + 1..list.len())
                .find(|&j| acts[j].as_ref().is_some_and(|b| undoes(first, b, ctx)))
            else {
                continue;
            };
            if (i + 1..list.len()).find(|&k| !list[k].is_extra()) != Some(j) {
                near.pair_apart += 1;
                continue;
            }
            if after && (broken(list[i]) || broken(list[j])) {
                near.unparsed += 1;
                continue;
            }
            out.push((list[i], list[j]));
        }
    }
    out
}

/// S2 undoes S1.
fn undoes(a: &Act, b: &Act, ctx: &Ctx<'_>) -> bool {
    if a.target != b.target || a.call != b.call {
        return false;
    }
    if !a.call {
        let flipped = ctx
            .table
            .augmented
            .iter()
            .any(|r| (a.verb == r.4 && b.verb == r.5) || (a.verb == r.5 && b.verb == r.4));
        return flipped && a.args == b.args;
    }
    ctx.table.inverse.iter().any(|(first, second, args)| {
        a.verb == *first
            && b.verb == *second
            && if args == "none" {
                b.bare
            } else {
                a.args == b.args
            }
    })
}

/// The statement as a call or an augmented assignment of a table row.
fn act(stmt: Node<'_>, src: &[u8], ctx: &Ctx<'_>) -> Option<Act> {
    call(stmt, src, ctx).or_else(|| augmented(stmt, src, ctx))
}

/// The statement's named child of this kind.
fn inner<'t>(stmt: Node<'t>, kind: &str) -> Option<Node<'t>> {
    children(stmt)
        .into_iter()
        .find(|c| c.is_named() && c.kind() == kind)
}

/// The statement as one method call on a receiver (`calls`).
fn call(stmt: Node<'_>, src: &[u8], ctx: &Ctx<'_>) -> Option<Act> {
    for (sk, ck, func, member, recv, method) in &ctx.table.calls {
        let Some(call) = (stmt.kind() == sk).then(|| inner(stmt, ck)).flatten() else {
            continue;
        };
        let holder = if func.is_empty() {
            Some(call)
        } else {
            call.child_by_field_name(func)
                .filter(|f| f.kind() == member)
        };
        let Some(holder) = holder else { continue };
        let (Some(r), Some(m)) = (
            holder.child_by_field_name(recv),
            holder.child_by_field_name(method),
        ) else {
            continue;
        };
        let args = call.child_by_field_name("arguments");
        return Some(Act {
            target: fold(text(r, src)),
            verb: text(m, src).to_owned(),
            args: args.map_or_else(String::new, |a| fold(text(a, src))),
            bare: args.is_none_or(|a| a.named_child_count() == 0),
            call: true,
        });
    }
    None
}

/// The statement as an augmented assignment (`augmented`).
fn augmented(stmt: Node<'_>, src: &[u8], ctx: &Ctx<'_>) -> Option<Act> {
    for (sk, nk, left, right, _, _) in &ctx.table.augmented {
        let node = if sk.is_empty() {
            (stmt.kind() == nk).then_some(stmt)
        } else {
            (stmt.kind() == sk).then(|| inner(stmt, nk)).flatten()
        };
        let Some(node) = node else { continue };
        let (Some(l), Some(r), Some(op)) = (
            node.child_by_field_name(left),
            node.child_by_field_name(right),
            node.child_by_field_name("operator"),
        ) else {
            continue;
        };
        return Some(Act {
            target: fold(text(l, src)),
            verb: text(op, src).to_owned(),
            args: fold(text(r, src)),
            bare: false,
            call: false,
        });
    }
    None
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/undone.rs"]
mod tests;
