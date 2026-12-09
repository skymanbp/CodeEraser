//! Kind 2 `overridden` (plan v2.36 step 6; design booklet
//! docs/reference/residue-track.md §5): a later write or definition
//! took over an earlier one that stayed.
//! - (d) dead store: an after-side `dead_store` (flow/1) whose writing
//!   statement stands on a KEPT line, which the before side does not
//!   hold for that line and variable, while an ADDED line of the same
//!   unit writes the variable after it. A new dead store on a kept line
//!   with no added later write is the near miss `store_alone`. When
//!   the before side already said that line's value of that variable is
//!   not read (a `dead_store` or `unused_local` finding there), the
//!   store was dead before the change: the near miss `store_unread`
//!   (ruling K2). One
//!   whose line stands at, holds or is under a parse error is not read
//!   (ruling C6, `unparsed`).
//! - (n) redefinition: crate::cancel::redefined.

use super::ctx::Ctx;
use super::flowed::Findings;
use super::shell::Units;
use super::{Measured, Row};
use crate::flow::lower::WRITE;
use crate::flow_report::Placed;

/// Kind 2's code (CE.Cancel.Cost).
pub const KIND: u8 = 2;

/// Way (d)'s rows of one pair.
pub fn rows(ctx: &Ctx<'_>, near: &mut Measured) -> Vec<Row> {
    stores(ctx, near)
}

/// (d): one row per new dead store on a kept line that an added later
/// write took over.
fn stores(ctx: &Ctx<'_>, near: &mut Measured) -> Vec<Row> {
    let (Some(flow), Some(units)) = (ctx.flow, ctx.after.units) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for p in Findings::of(&flow.after, "dead_store") {
        let line = (p.line as usize).saturating_sub(1);
        if !ctx.delta.is_kept(line) {
            continue;
        }
        if held_before(ctx, &flow.before, p, line) {
            near.store_unread += 1;
            continue;
        }
        let later = later_writes(ctx, units, p);
        if later == 0 {
            near.store_alone += 1;
            continue;
        }
        let lines: Vec<usize> = super::flowed::lines_of(p).collect();
        if ctx.broken_lines(line, line) {
            near.unparsed += 1;
            continue;
        }
        let mut r = Row::new(KIND, line + 1);
        r.tokens = ctx.after_tokens(&lines);
        r.old = 1;
        r.new = later;
        r.reindented = ctx.delta.is_reindented(line);
        out.push(r);
    }
    out
}

/// The before side already said the value on the line this one was
/// kept from is not read — any flow finding of that variable and line
/// of the kinds `dead_store` or `unused_local` (ruling K2, near miss
/// `store_unread`).
fn held_before(ctx: &Ctx<'_>, before: &[Placed], p: &Placed, line: usize) -> bool {
    let Some(b) = ctx.delta.before_of(line) else {
        return false;
    };
    ["dead_store", "unused_local"].iter().any(|kind| {
        Findings::of(before, kind)
            .any(|q| q.var == p.var && (q.line as usize).saturating_sub(1) == b)
    })
}

/// The writes of the dead store's variable, in its unit, on ADDED lines
/// after it.
fn later_writes(ctx: &Ctx<'_>, units: &Units<'_>, p: &Placed) -> u32 {
    let Some(unit) = units.units.get(p.nth).and_then(|v| v.lowered.as_ref()) else {
        return 0;
    };
    let Some(var) = &p.var else { return 0 };
    let legend = &unit.legend;
    let named = |v: i64| usize::try_from(v).ok().and_then(|v| legend.var_name.get(v)) == Some(var);
    let line_of = |seq: i64| {
        usize::try_from(seq)
            .ok()
            .and_then(|s| legend.stmt_at.get(s))
            .map(|at| at.0)
    };
    unit.uses
        .iter()
        .filter(|u| u[2] == WRITE && named(u[1]))
        .filter_map(|u| line_of(u[0]))
        .filter(|&l| l > p.line && ctx.delta.is_added(l as usize - 1))
        .count() as u32
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/overridden.rs"]
mod tests;
