//! Macro-shaped arguments (the flow-macro lane, ruling R3; §5.1 rule 7):
//! one file cannot tell a macro from a function, and a macro may run an
//! argument zero times, twice or under a handler. A call whose argument
//! is or holds a statement — which only a macro takes — makes its unit
//! dynamic; a variable written or updated in a call's argument list is
//! address-taken (access_write.rs reads `in_args`). A GNU statement
//! expression is read by the same test (R15). Nested unit bodies
//! (a lambda, a local function) are not searched: their statements are
//! theirs.

use super::build::Lowerer;
use crate::scan::ast::{children, preorder};
use crate::scan::functions;
use tree_sitter::Node;

impl Lowerer<'_> {
    /// The argument lists of a FlowSpec::macro_args call (none for any
    /// other node).
    fn macro_arg_lists<'t>(&self, node: Node<'t>) -> Vec<Node<'t>> {
        self.rows_at(&self.flow.macro_args, node)
    }

    /// The children of `node` at the positions its kind's (kind,
    /// position) rows name.
    pub(super) fn rows_at<'t>(&self, rows: &[(String, String)], node: Node<'t>) -> Vec<Node<'t>> {
        let rows = rows.iter().filter(|(k, _)| k == node.kind());
        rows.flat_map(|(_, pos)| self.at(node, pos, &[])).collect()
    }

    /// Whether an argument list holds a statement outside every nested
    /// unit body.
    fn holds_statement(&self, list: Node<'_>) -> bool {
        let f = self.flow;
        let open = |n: Node<'_>| {
            !(functions::is_unit_node(n, self.src, self.scan) || self.is(&f.capture_kinds, n))
        };
        preorder(list, open, children)
            .into_iter()
            .any(|n| n.id() != list.id() && self.is(&f.macro_arg_statements, n))
    }

    /// Entering a node: on a FlowSpec::macro_args call, a statement
    /// among its arguments makes the unit dynamic and the address-taken
    /// mark goes on for its children; at a FlowSpec::statement_exprs
    /// position a statement (a GNU statement expression, R15) makes the
    /// unit dynamic too. The mark to restore after them.
    pub(super) fn enter_call(&mut self, node: Node<'_>) -> bool {
        let was = self.in_args;
        let exprs = self.rows_at(&self.flow.statement_exprs, node);
        if exprs.iter().any(|e| self.holds_statement(*e)) {
            self.dynamic_here();
        }
        let lists = self.macro_arg_lists(node);
        if !lists.is_empty() {
            if lists.iter().any(|l| self.holds_statement(*l)) {
                self.dynamic_here();
            }
            self.in_args = true;
        }
        was
    }
}
