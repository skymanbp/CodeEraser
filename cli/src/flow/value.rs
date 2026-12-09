//! R13 (the flow-macro lane, BRIEF 12.2): an assignment expression, a
//! compound assignment, a prefix update and a named expression yield
//! the value just stored. Where that value is used, the variable is
//! read right after the write, on the same statement. A discarding
//! position (FlowSpec::value_flow `drop`: an expression statement's
//! whole expression, a comma's operands but the last, a C-style for's
//! init and update) uses nothing; a `pass` parent hands the value on
//! (parentheses, a comma's last operand); `last` passes its last child
//! and drops the rest (TypeScript's sequence). Any other parent uses
//! it. A postfix update yields the old value: no row, no read.

use super::build::{Lowerer, READ};
use super::rows::{Effect, Order};
use tree_sitter::Node;

impl Lowerer<'_> {
    /// Whether `node` yields the value it stores (FlowSpec::value_yields):
    /// a `prefix` row only when the operator comes before the operand.
    fn yields(&self, node: Node<'_>) -> bool {
        self.flow.value_yields.iter().any(|(kind, token, order)| {
            super::at::fits(node, kind, token)
                && (*order == Order::Always || node.child(0).is_some_and(|c| !c.is_named()))
        })
    }

    /// Whether the value of `node` reaches a use: climbed through every
    /// `pass` parent, stopped by a `drop`, used at any other parent.
    fn value_used(&self, node: Node<'_>) -> bool {
        let mut child = node;
        while let Some(parent) = child.parent() {
            let row = self.flow.value_flow.iter().find(|(kind, pos, _)| {
                kind == parent.kind() && self.at(parent, pos, &[]).contains(&child)
            });
            let Some((_, pos, effect)) = row else {
                return true;
            };
            let last = self.at(parent, pos, &[]).last() == Some(&child);
            match effect {
                Effect::Pass => child = parent,
                Effect::Last if last => child = parent,
                Effect::Drop | Effect::Last => return false,
            }
        }
        true
    }

    /// R13: the variables `node` itself stores — its targets that are a
    /// name, or a destructuring pattern's names — are read once more
    /// when it yields the stored value to a use. A store nested in a
    /// member, index or deref target's own sub-expression is judged by
    /// its own node (`a[i++] = v` reads no `i` again).
    pub(super) fn stored_value(&mut self, node: Node<'_>, targets: &[Node<'_>]) {
        if self.local_only || !self.yields(node) || !self.value_used(node) {
            return;
        }
        let mut parts = Vec::new();
        targets
            .iter()
            .for_each(|&t| self.target_parts(t, &mut parts));
        for (part, name) in parts {
            let name = name.then(|| self.text(part));
            if let Some(name) = name.filter(|n| !self.flow.discard_names.contains(n))
                && let Some(v) = self.resolve(&name)
            {
                self.access(v, READ);
            }
        }
    }
}
