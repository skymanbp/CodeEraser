//! Kind 4's (p) way (plan v2.36 step 5; design booklet
//! docs/reference/residue-track.md §5): the parameter at position i is
//! named `n` before and `_n` after, the before body reads `n` and the
//! after body does not read `_n` — the name now says "unused" over a
//! use that was cut. Parameters and reads are flow's variable and
//! access rows. A rename of a parameter the before body never read is
//! the near miss `unread`; a signature a contract fixes (stub::fixed)
//! sets bit 0 and is no site.

use super::shell::Pair;
use super::{BIT_FIXED, BIT_PARAM, KIND_SHELL, Measured, Row};
use crate::flow::lower::{PARAM, Unit, WRITE};

/// The parameters of a lowered unit in order: (variable, name).
fn params(unit: &Unit) -> Vec<(i64, &str)> {
    unit.vars
        .iter()
        .filter(|v| v[2] >> PARAM & 1 == 1)
        .map(|v| (v[0], unit.legend.var_name[v[0] as usize].as_str()))
        .collect()
}

/// The reads of one variable: its accesses that are not plain writes.
fn reads(unit: &Unit, var: i64) -> u32 {
    unit.uses
        .iter()
        .filter(|u| u[1] == var && u[2] != WRITE)
        .count() as u32
}

/// One row per parameter renamed `n` → `_n` whose old name the before
/// body read and whose new name the after body does not.
pub fn rows(pair: &Pair<'_, '_>, near: &mut Measured) -> Vec<Row> {
    let mut out = Vec::new();
    let fixed = || super::stub::fixed(pair.a.node, pair.after.src, pair.lang, pair.table);
    for ((vb, old), (va, new)) in params(pair.lb).into_iter().zip(params(pair.la)) {
        if new.strip_prefix('_') != Some(old) {
            continue;
        }
        let read = reads(pair.lb, vb);
        if read == 0 {
            near.unread += 1;
            continue;
        }
        if reads(pair.la, va) > 0 {
            continue;
        }
        let mut row = Row::new(KIND_SHELL, pair.a.start_line);
        row.tokens = read;
        row.old = 1;
        row.new = 1;
        row.extra = 1 << BIT_PARAM | u32::from(fixed()) << BIT_FIXED;
        out.push(row);
    }
    out
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/params.rs"]
mod tests;
