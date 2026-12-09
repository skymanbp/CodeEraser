//! Which units kind 4 compares before to after (plan v2.36 step 5,
//! part C rulings C1 and C2). Only named units: among anonymous ones
//! (a closure, a lambda, a function value no binding statement names)
//! the identity is only an ordinal, and a closure's parameter list
//! belongs to the function it is passed to. Named units group by key
//! and container chain (crate::fourclass::anchor's chain, without the
//! ordinal): units whose text is byte-identical on both sides pair
//! first; the rest pair in order only when equally many remain on each
//! side, and otherwise none of the rest pairs — an `@overload` stub
//! inserted before a definition, or a unit added beside another that
//! changed, leaves the ordinal no reading.

use super::shell::{Units, View};
use std::collections::BTreeMap;

/// An anchor's container chain (the anchor is `chain#ordinal`).
pub(super) fn chain(anchor: &str) -> &str {
    anchor.split_once('#').map_or(anchor, |(c, _)| c)
}

/// The named units of one side grouped by (key, chain), in order.
pub(super) fn groups<'u>(side: &'u Units<'_>) -> BTreeMap<(&'u str, &'u str), Vec<usize>> {
    let mut out: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
    for (i, v) in side.units.iter().enumerate().filter(|(_, v)| v.named) {
        out.entry((v.key.as_str(), chain(&v.anchor)))
            .or_default()
            .push(i);
    }
    out
}

/// The (before, after) unit index pairs kind 4 reads.
pub(super) fn pairs(before: &Units<'_>, after: &Units<'_>) -> Vec<(usize, usize)> {
    let text = |side: &Units<'_>, v: &View<'_>| crate::scan::ast::text(v.node, side.src).to_owned();
    let mut out = Vec::new();
    let theirs = groups(after);
    for (group, mine) in groups(before) {
        let Some(theirs) = theirs.get(&group) else {
            continue;
        };
        let (mut left, mut right) = (mine.clone(), theirs.clone());
        for &b in &mine {
            let same = right
                .iter()
                .position(|&a| text(after, &after.units[a]) == text(before, &before.units[b]));
            if let Some(at) = same {
                out.push((b, right.remove(at)));
                left.retain(|&x| x != b);
            }
        }
        if left.len() == right.len() {
            out.extend(left.into_iter().zip(right));
        }
    }
    out
}

/// Whether the before side holds a named unit with this key under this
/// chain.
pub(super) fn keyed(side: &Units<'_>, key: &str, anchor: &str) -> bool {
    side.units
        .iter()
        .any(|v| v.named && v.key == key && chain(&v.anchor) == chain(anchor))
}
