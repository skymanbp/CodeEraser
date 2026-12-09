//! A file's macros (the flow-macro lane, F1, F2 and R12; §5.1 rules 7
//! and 10), read once beside the noreturn names (finish.rs). A macro
//! whose body holds a jump token — `{ if (r == -1) break; }` — moves
//! control out of the unit that invokes it, a jump the unit's own tree
//! never shows: a unit invoking one carries the dynamic flag, so the
//! core judges nothing in it (F1, F2). A C macro's body may name a local
//! of the unit that names the macro (`#define LOG printf("%d", count)`):
//! a read or write the unit's tree never shows, so such a local is
//! address-taken (R12). A macro another file defines is not read (one
//! file, one tree).

use super::build::{ADDRESS, Lowerer};
use super::spec::FlowSpec;
use crate::scan::ast::{children, preorder};
use crate::scan::lang::Lang;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use tree_sitter::Node;

/// Each macro of a file with its body's tokens, its own parameters
/// left out (FlowSpec::macro_params).
pub(crate) type Bodies = BTreeMap<String, BTreeSet<String>>;

/// The file's macros: the jump macros (a definition whose body holds a
/// jump word, and — read to a fixed point — one whose body names
/// another), and every body's tokens for R12 (empty unless the table
/// sets macro_locals).
pub(super) fn macros_in_file(
    root: Node<'_>,
    src: &[u8],
    lang: Lang,
    flow: &FlowSpec,
) -> (HashSet<String>, Bodies) {
    let mut bodies = Bodies::new();
    if flow.jump_macros.is_empty() {
        return (HashSet::new(), bodies);
    }
    for node in preorder(root, |_| true, children) {
        for (_, name, body) in flow.jump_macros.iter().filter(|(k, _, _)| k == node.kind()) {
            let at = |pos: &str| super::at::at(node, pos, &[], &[]);
            let Some(name) = at(name).first().map(|n| text(*n, src)) else {
                continue;
            };
            let params = params_of(node, src, flow);
            let words = bodies.entry(name).or_default();
            for b in at(body) {
                let toks = tokens(b, src, lang, flow);
                words.extend(toks.into_iter().filter(|t| !params.contains(t)));
            }
        }
    }
    let jumps = closure(&bodies, flow);
    if !flow.macro_locals {
        bodies.clear();
    }
    (jumps, bodies)
}

/// A definition's own parameter names (FlowSpec::macro_params).
fn params_of(node: Node<'_>, src: &[u8], flow: &FlowSpec) -> BTreeSet<String> {
    let rows = flow.macro_params.iter().filter(|(k, _)| k == node.kind());
    rows.flat_map(|(_, pos)| super::at::at(node, pos, &[], &[]))
        .flat_map(|list| preorder(list, |_| true, children))
        .filter(|n| n.child_count() == 0)
        .map(|n| text(n, src))
        .collect()
}

/// The jump macros among the bodies: a jump word, then the closure.
fn closure(bodies: &BTreeMap<String, BTreeSet<String>>, flow: &FlowSpec) -> HashSet<String> {
    let mut jump: HashSet<String> = bodies
        .iter()
        .filter(|(_, w)| w.iter().any(|t| flow.jump_words.contains(t)))
        .map(|(n, _)| n.clone())
        .collect();
    loop {
        let more: Vec<String> = bodies
            .iter()
            .filter(|(n, w)| !jump.contains(*n) && w.iter().any(|t| jump.contains(t)))
            .map(|(n, _)| n.clone())
            .collect();
        if more.is_empty() {
            return jump;
        }
        jump.extend(more);
    }
}

fn text(node: Node<'_>, src: &[u8]) -> String {
    node.utf8_text(src).unwrap_or("").trim().to_owned()
}

/// A body's tokens: its leaves outside the opaque kinds, a repeating
/// `?` left out; a body that is one leaf (a C macro's raw text) read as
/// the file's grammar reads that text.
fn tokens(body: Node<'_>, src: &[u8], lang: Lang, flow: &FlowSpec) -> Vec<String> {
    if body.child_count() > 0 {
        return leaves(body, src, flow);
    }
    let raw = body.utf8_text(src).unwrap_or("");
    match crate::scan::ast::parse_lang(raw, lang) {
        Some(tree) => leaves(tree.root_node(), raw.as_bytes(), flow),
        None => Vec::new(),
    }
}

fn leaves(node: Node<'_>, src: &[u8], flow: &FlowSpec) -> Vec<String> {
    let open = |n: Node<'_>| !flow.jump_opaque.iter().any(|k| k == n.kind());
    preorder(node, open, children)
        .into_iter()
        .filter(|n| n.child_count() == 0 && !repeats(*n, src, flow))
        .map(|n| text(n, src))
        .collect()
}

/// A `?` closing a repetition group: under a jump_repeats kind, right
/// after the group's close token or after one token past it.
fn repeats(node: Node<'_>, src: &[u8], flow: &FlowSpec) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    let Some((_, close)) = flow.jump_repeats.iter().find(|(k, _)| k == parent.kind()) else {
        return false;
    };
    let is_close = |n: Node<'_>| n.child_count() == 0 && text(n, src) == *close;
    let Some(prev) = node.prev_sibling() else {
        return false;
    };
    text(node, src) == "?"
        && (is_close(prev)
            || (prev.child_count() == 0 && prev.prev_sibling().is_some_and(is_close)))
}

impl Lowerer<'_> {
    /// R12, read after the unit is lowered: every macro of the file the
    /// unit names, and those their bodies name in turn; a variable of
    /// the unit spelled by a token of one of those bodies is
    /// address-taken.
    pub(super) fn macro_taken(&mut self, unit: Node<'_>) {
        let bodies = self.macro_bodies;
        if bodies.is_empty() {
            return;
        }
        let mut todo: Vec<String> = preorder(unit, |_| true, children)
            .into_iter()
            .filter(|n| self.is(&self.flow.ident_kinds, *n))
            .map(|n| self.text(n))
            .filter(|t| bodies.contains_key(t))
            .collect();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        while let Some(m) = todo.pop() {
            if !seen.insert(m.clone()) {
                continue;
            }
            let words = &bodies[&m];
            todo.extend(words.iter().filter(|w| bodies.contains_key(*w)).cloned());
            for v in self.vars.iter_mut().filter(|v| words.contains(&v.name)) {
                v.flags |= 1 << ADDRESS;
            }
        }
    }

    /// Whether the node invokes a jump macro of the file (F2): it is a
    /// jump_sites node naming one, or the name such a node holds.
    pub(super) fn jump_invoked(&self, node: Node<'_>) -> bool {
        if self.jumps.is_empty() {
            return false;
        }
        self.flow.jump_sites.iter().any(|(kind, pos)| {
            let holder = match node.kind() == kind {
                true => Some(node),
                false => node.parent().filter(|p| p.kind() == kind),
            };
            holder.is_some_and(|h| {
                self.at(h, pos, &[]).into_iter().any(|n| {
                    (h.id() == node.id() || n.id() == node.id())
                        && self
                            .jumps
                            .contains(self.text(n).rsplit("::").next().unwrap_or(""))
                })
            })
        })
    }
}
