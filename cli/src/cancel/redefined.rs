//! Kind 2 `overridden`, way (n) (plan v2.36 step 6, ruling C4; design
//! booklet docs/reference/residue-track.md §5), where the cancel table
//! says a later definition of a name replaces an earlier one. Units are
//! grouped by the tree: each named unit's member is the child of its
//! nearest enclosing statement list (the table's `lists`) that holds
//! it, a decorator wrapper (`decorators`) being such a member. A kept
//! definition K (byte-identical with exactly one before unit B of its
//! key) gets a row when K's list holds more same-key undecorated
//! definitions after K than B's list held after B: `new` is that
//! difference. A decorated K or a decorated later L is not read (a
//! decorator may register instead of replace): the near miss
//! `decorated` counts only what the change brought, a later decorated L
//! whose first line is ADDED, or a later L whose first line is ADDED
//! under a decorated K (holdout ruling H1 of step 6). K is read only
//! when no statement between K and the next later undecorated same-key
//! definition in its list holds a name leaf (the table's `name_leaves`)
//! spelling the definition's simple name, the last segment of a dotted
//! name: an earlier definition used before the name is bound again was
//! not replaced unused (ruling K1, near miss `redefined_used`); same-key definitions added before K in its list are the
//! near miss `redefined_before`; definitions in the two arms of one
//! conditional stand in two lists and are never read together. A
//! candidate at, holding or under a parse error is not read (ruling C6,
//! `unparsed`).

use super::ctx::{Ctx, broken};
use super::shell::Units;
use super::spec::CancelSpec;
use super::{Measured, Row, overridden::KIND};
use crate::scan::ast::text;
use tree_sitter::Node;

/// One named unit as a member of a statement list.
struct Member<'t> {
    unit: usize,
    key: &'t str,
    /// The list node's id.
    list: usize,
    /// The member's start byte, its order in the list.
    at: usize,
    decorated: bool,
    node: Node<'t>,
}

/// Way (n)'s rows of one pair.
pub fn rows(ctx: &Ctx<'_>, near: &mut Measured) -> Vec<Row> {
    let (true, Some(b), Some(a)) = (ctx.table.redefinition, ctx.before.units, ctx.after.units)
    else {
        return Vec::new();
    };
    let (before, after) = (members(b, ctx.table), members(a, ctx.table));
    let mut out = Vec::new();
    for k in &after {
        let body = text(a.units[k.unit].node, a.src);
        let mut same = before
            .iter()
            .filter(|m| m.key == k.key && text(b.units[m.unit].node, b.src) == body);
        let (Some(bm), None) = (same.next(), same.next()) else {
            continue;
        };
        if let Some(r) = row(ctx, a, (&after, k), (&before, bm), near) {
            out.push(r);
        }
    }
    out
}

/// K's row against B, or None (near misses counted).
fn row(
    ctx: &Ctx<'_>,
    a: &Units<'_>,
    (after, k): (&[Member<'_>], &Member<'_>),
    (before, b): (&[Member<'_>], &Member<'_>),
    near: &mut Measured,
) -> Option<Row> {
    let later: Vec<&Member<'_>> = siblings(after, k).filter(|m| m.at > k.at).collect();
    let added = |m: &&&Member<'_>| ctx.delta.is_added(m.node.start_position().row);
    if k.decorated {
        near.decorated += later.iter().filter(added).count();
        return None;
    }
    near.decorated += later.iter().filter(added).filter(|m| m.decorated).count();
    let next = later.iter().filter(|m| !m.decorated).min_by_key(|m| m.at);
    if next.is_some_and(|n| used_between(ctx, a, k, n)) {
        near.redefined_used += 1;
        return None;
    }
    let undecorated = |side: &[Member<'_>], m: &Member<'_>, after_it: bool| {
        siblings(side, m)
            .filter(|s| !s.decorated && (s.at > m.at) == after_it && s.at != m.at)
            .count()
    };
    let earlier = undecorated(after, k, false).saturating_sub(undecorated(before, b, false));
    near.redefined_before += earlier;
    let new = undecorated(after, k, true).saturating_sub(undecorated(before, b, true));
    if new == 0 {
        return None;
    }
    if broken(k.node) || later.iter().any(|m| broken(m.node)) {
        near.unparsed += 1;
        return None;
    }
    let view = &a.units[k.unit];
    let mut r = Row::new(KIND, view.start_line);
    r.tokens = view
        .node
        .child_by_field_name("body")
        .map_or(0, |body| super::shell::body_tokens(body, ctx.lang));
    r.old = 1;
    r.new = new as u32;
    r.extra = 1;
    Some(r)
}

/// A statement of K's list between K and `next` holds a name leaf
/// spelling K's simple name (ruling K1).
fn used_between(ctx: &Ctx<'_>, a: &Units<'_>, k: &Member<'_>, next: &Member<'_>) -> bool {
    // the key is `name/params` (crate::fourclass::units::key)
    let name = k.key.rsplit_once('/').map_or(k.key, |(n, _)| n);
    let simple = name.rsplit(['.', ':']).next().unwrap_or(name);
    let Some(list) = k.node.parent() else {
        return false;
    };
    let between = crate::scan::ast::children(list)
        .into_iter()
        .filter(|s| s.start_byte() >= k.node.end_byte() && s.end_byte() <= next.at);
    let names = &ctx.table.name_leaves;
    between.into_iter().any(|s| {
        let mut stack = vec![s];
        while let Some(n) = stack.pop() {
            if n.child_count() == 0
                && names.iter().any(|kd| kd == n.kind())
                && text(n, a.src) == simple
            {
                return true;
            }
            stack.extend(crate::scan::ast::children(n));
        }
        false
    })
}

/// The same-key members of `m`'s list (`m` among them).
fn siblings<'a, 't>(
    side: &'a [Member<'t>],
    m: &'a Member<'t>,
) -> impl Iterator<Item = &'a Member<'t>> {
    side.iter()
        .filter(move |s| s.list == m.list && s.key == m.key)
}

/// Every named unit of one side that is held by a statement list.
fn members<'t>(side: &'t Units<'t>, table: &CancelSpec) -> Vec<Member<'t>> {
    let is = |kinds: &[String], n: Node<'_>| kinds.iter().any(|k| k == n.kind());
    let mut out = Vec::new();
    for (unit, v) in side.units.iter().enumerate().filter(|(_, v)| v.named) {
        let mut member = v.node;
        while let Some(parent) = member.parent() {
            if is(&table.lists, parent) {
                out.push(Member {
                    unit,
                    key: v.key.as_str(),
                    list: parent.id(),
                    at: member.start_byte(),
                    decorated: is(&table.decorators, member),
                    node: member,
                });
                break;
            }
            member = parent;
        }
    }
    out
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/redefined.rs"]
mod tests;
