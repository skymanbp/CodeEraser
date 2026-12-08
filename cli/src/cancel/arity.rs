//! Kind 4's near miss `rearity` (plan v2.36 step 5): a hollow unit on
//! the after side that pairs with nothing before, while the before side
//! holds a unit of the same name under the same container chain, of
//! another arity, that is not hollow — a body moved into a new
//! signature, or a stub left beside a rename of the live one. Counted,
//! never a row: the pairing that kind 4 judges is by key, and the key
//! carries the arity.

use super::pairing::{chain, keyed};
use super::shell::{Units, View, classes, hollow};
use super::spec::CancelSpec;
use crate::scan::lang::Lang;

/// A unit key's name (the key is `name/arity`, fourclass::units::key).
fn name(key: &str) -> &str {
    key.rsplit_once('/').map_or(key, |(n, _)| n)
}

/// The unit's body is zero statements or one stub (None = no body or
/// not lowered).
fn is_hollow(side: &Units<'_>, view: &View<'_>, lang: Lang, table: &CancelSpec) -> Option<bool> {
    let unit = view.lowered.as_ref()?;
    Some(hollow(&classes(side, view, unit, lang, table)?))
}

/// The after-side start lines of the named units counted as `rearity`.
pub(super) fn rearity(
    before: &Units<'_>,
    after: &Units<'_>,
    lang: Lang,
    table: &CancelSpec,
) -> Vec<usize> {
    let live = |a: &View<'_>, b: &View<'_>| {
        b.named
            && name(&b.key) == name(&a.key)
            && chain(&b.anchor) == chain(&a.anchor)
            && b.key != a.key
            && is_hollow(before, b, lang, table) == Some(false)
    };
    after
        .units
        .iter()
        .filter(|a| a.named && !keyed(before, &a.key, &a.anchor))
        .filter(|a| is_hollow(after, a, lang, table) == Some(true))
        .filter(|a| before.units.iter().any(|b| live(a, b)))
        .map(|a| a.start_line)
        .collect()
}
