//! Kind 1 `switched` (plan v2.36 step 6; design booklet
//! docs/reference/residue-track.md §5): live statements were switched
//! off without being deleted.
//! - (g) literal guard: a conditional whose condition is literally false
//!   (crate::cancel::cond) stands on an ADDED line, and among the lines
//!   its body governs at least one is KEPT and CODE and was not already
//!   governed by a literally false condition before. A guard whose
//!   governed code lines are all added is the near miss `guard_added`.
//!   When the before conditional (the innermost before-side conditional
//!   governing the before line of the first kept governed line) already
//!   carried a false literal — whole condition, top-level conjunct, or
//!   an argument of a call that is one of those — the false was not
//!   added: the near miss `guard_carried` (ruling J2;
//!   crate::cancel::cond::carried).
//! - (u) unreachable: an after-side `unreachable` run (flow/1) holds a
//!   KEPT CODE line no before-side run holds, and no literal guard of
//!   this side governs it (that line is the guard's row, never a second
//!   one). A new run whose code lines are all added is the near miss
//!   `run_added`. Where the table says a call-shaped statement may be a
//!   macro that jumps (`jump_before_run`: C, C++, Rust), a run is read
//!   only when the statement just before it in its list, comments
//!   aside, is a jump (the flow table's return, throw, break, continue,
//!   goto and yield kinds); otherwise the near miss `run_indirect`
//!   (ruling J1). This is a reading rule over the tree, not a second
//!   judgment of reachability: the flow family decides what is
//!   unreachable, and kind 1 only declines to read a run flow reached
//!   through something other than a direct jump.
//! - Neither way reads a guard or run at, holding or under a parse error
//!   (ruling C6, `unparsed`).

use super::cond::{Guard, carried, guards};
use super::ctx::Ctx;
use super::flowed::{Findings, lines_of};
use super::{Measured, Row};
use std::collections::BTreeSet;

/// Kind 1's code (CE.Cancel.Cost).
pub const KIND: u8 = 1;

/// Both ways' rows of one pair.
pub fn rows(ctx: &Ctx<'_>, near: &mut Measured) -> Vec<Row> {
    let after_guards = guards(ctx.after.root, ctx.after.src, ctx.table);
    let mut out = literal(ctx, &after_guards, near);
    out.extend(unreachable(ctx, &after_guards, near));
    out
}

/// (g): one row per new literal guard over kept code.
fn literal(ctx: &Ctx<'_>, after: &[Guard], near: &mut Measured) -> Vec<Row> {
    let before: BTreeSet<usize> = guards(ctx.before.root, ctx.before.src, ctx.table)
        .into_iter()
        .flat_map(|g| g.governed)
        .collect();
    let mut out = Vec::new();
    for g in after.iter().filter(|g| ctx.delta.is_added(g.cond_line)) {
        let body = g.governed.iter().copied().filter(|&l| l != g.cond_line);
        let first_kept = body.clone().find(|&l| ctx.kept_code(l));
        if first_kept
            .and_then(|l| ctx.delta.before_of(l))
            .is_some_and(|b| carried(ctx.before.root, ctx.before.src, ctx.table, b))
        {
            near.guard_carried += 1;
            continue;
        }
        let (off, added, any_kept) = split(ctx, body, &before, &BTreeSet::new());
        if off.is_empty() {
            near.guard_added += usize::from(!any_kept && added > 0);
            continue;
        }
        if g.broken {
            near.unparsed += 1;
            continue;
        }
        out.push(row(ctx, g.cond_line, &off, added, 0));
    }
    out
}

/// (u): one row per new unreachable run over kept code.
fn unreachable(ctx: &Ctx<'_>, guards: &[Guard], near: &mut Measured) -> Vec<Row> {
    let Some(flow) = ctx.flow else {
        return Vec::new();
    };
    let before: BTreeSet<usize> = Findings::unreachable_lines(&flow.before)
        .into_iter()
        .collect();
    let guarded: BTreeSet<usize> = guards
        .iter()
        .flat_map(|g| g.governed.iter().copied())
        .collect();
    let mut out = Vec::new();
    for run in Findings::of(&flow.after, "unreachable") {
        let (off, added, any_kept) = split(ctx, lines_of(run), &before, &guarded);
        if off.is_empty() {
            near.run_added += usize::from(added > 0 && !any_kept);
            continue;
        }
        if ctx.broken_lines(*lines_of(run).start(), *lines_of(run).end()) {
            near.unparsed += 1;
            continue;
        }
        if ctx.table.jump_before_run && !after_jump(ctx, *lines_of(run).start()) {
            near.run_indirect += 1;
            continue;
        }
        out.push(row(ctx, *lines_of(run).start(), &off, added, 1));
    }
    out
}

/// Lines a switch governs, split: the kept code lines it turned off
/// (none a before-side switch already governed, none in `skip`), the
/// added code lines, and whether any kept code line was among them.
fn split(
    ctx: &Ctx<'_>,
    lines: impl Iterator<Item = usize>,
    before: &BTreeSet<usize>,
    skip: &BTreeSet<usize>,
) -> (Vec<usize>, u32, bool) {
    let (mut off, mut added, mut any_kept) = (Vec::new(), 0, false);
    for l in lines {
        if ctx.kept_code(l) {
            any_kept = true;
            let fresh = ctx.delta.before_of(l).is_none_or(|b| !before.contains(&b));
            if fresh && !skip.contains(&l) {
                off.push(l);
            }
        } else if ctx.added_code(l) {
            added += 1;
        }
    }
    (off, added, any_kept)
}

/// The statement starting on after line `line` (0-based) follows a jump
/// statement in its list, comment nodes aside (ruling J1).
fn after_jump(ctx: &Ctx<'_>, line: usize) -> bool {
    let Some(flow) = crate::flow::spec::spec(ctx.lang) else {
        return false;
    };
    let text = std::str::from_utf8(ctx.after.src).unwrap_or("");
    let indent = text
        .split('\n')
        .nth(line)
        .map_or(0, |s| s.len() - s.trim_start().len());
    let at = tree_sitter::Point::new(line, indent);
    let Some(mut stmt) = ctx.after.root.descendant_for_point_range(at, at) else {
        return false;
    };
    while let Some(parent) = stmt
        .parent()
        .filter(|p| p.start_byte() == stmt.start_byte())
    {
        stmt = parent;
    }
    let mut prev = stmt.prev_named_sibling();
    while let Some(p) = prev.filter(|p| p.is_extra()) {
        prev = p.prev_named_sibling();
    }
    let jumps = [
        &flow.return_kinds,
        &flow.throw_kinds,
        &flow.break_kinds,
        &flow.continue_kinds,
        &flow.yield_kinds,
    ];
    let is_jump = |n: tree_sitter::Node<'_>| {
        jumps.iter().any(|k| k.iter().any(|j| j == n.kind()))
            || flow.gotos.iter().any(|(k, _)| k == n.kind())
    };
    prev.is_some_and(|p| {
        is_jump(p)
            || p.named_child(0)
                .is_some_and(|c| p.named_child_count() == 1 && is_jump(c))
    })
}

fn row(ctx: &Ctx<'_>, line: usize, off: &[usize], added: u32, extra: u32) -> Row {
    let mut r = Row::new(KIND, line + 1);
    r.tokens = ctx.after_tokens(off);
    r.old = off.len() as u32;
    r.new = added;
    r.extra = extra;
    r.reindented = off.iter().all(|&l| ctx.delta.is_reindented(l));
    r
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/switched.rs"]
mod tests;
