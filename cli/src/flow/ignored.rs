//! Locals named or annotated to be ignored, and statements that spell
//! nothing (the flow-macro lane, rulings R9 and R11; §5.1 rules 5 and
//! 10). A Java local whose name opens with a FlowSpec::ignored_prefixes
//! word, or whose declaration carries `@SuppressWarnings("unused")`,
//! states its intent: it is ignored (exempt from unused_local only, as a
//! leading `_` is everywhere), never address-taken — a store it never
//! reads is still dead. A stray `;` is no statement: never lowered, so
//! never reported unreachable.

use super::build::{IGNORED, Lowerer, PARAM};
use crate::scan::ast::{ancestors, children, preorder};
use tree_sitter::Node;

impl Lowerer<'_> {
    /// A statement that spells nothing: a FlowSpec::empty_kinds node, or
    /// a FlowSpec::empty_bare one holding no named child (C's `;`).
    pub(super) fn spells_nothing(&self, node: Node<'_>) -> bool {
        self.is(&self.flow.empty_kinds, node)
            || (self.is(&self.flow.empty_bare, node) && self.kids(node).is_empty())
    }

    /// R9a: the variables declared since `before` are ignored.
    pub(super) fn ignore_from(&mut self, before: usize) {
        for v in &mut self.vars[before..] {
            v.flags |= 1 << IGNORED;
        }
    }

    /// R9b and R9c, read after the unit is lowered: a local named with
    /// an ignored prefix, or declared under an ignoring annotation.
    pub(super) fn ignored_marks(&mut self, unit: Node<'_>) {
        let f = self.flow;
        if f.ignored_prefixes.is_empty() && f.ignored_annotations.is_empty() {
            return;
        }
        for v in 0..self.vars.len() {
            if self.vars[v].flags >> PARAM & 1 == 1 {
                continue;
            }
            let named = f
                .ignored_prefixes
                .iter()
                .any(|p| self.vars[v].name.starts_with(p.as_str()));
            if named || self.binder_of(unit, v).is_some_and(|b| self.annotated(b)) {
                self.vars[v].flags |= 1 << IGNORED;
            }
        }
    }

    /// The binder's declaration — an ancestor before the nearest block —
    /// carries, as a child or a child's child, an annotation of the
    /// table naming the word as a string among its arguments.
    fn annotated(&self, binder: Node<'_>) -> bool {
        ancestors(binder)
            .take_while(|a| !self.is(&self.flow.block_kinds, *a))
            .flat_map(|a| self.kids(a))
            .flat_map(|c| std::iter::once(c).chain(self.kids(c)))
            .any(|n| self.ignoring(n))
    }

    /// An annotation node of a FlowSpec::ignored_annotations row: its
    /// kind, its `name` the row's name, the word quoted inside it.
    fn ignoring(&self, n: Node<'_>) -> bool {
        self.flow
            .ignored_annotations
            .iter()
            .any(|(kind, name, word)| {
                n.kind() == kind
                    && n.child_by_field_name("name")
                        .is_some_and(|x| self.text(x) == *name)
                    && preorder(n, |_| true, children)
                        .into_iter()
                        .any(|s| self.text(s) == format!("\"{word}\""))
            })
    }
}
