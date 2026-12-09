//! The reads a grammar hides (plan v2.31 step 4 E; design booklet
//! docs/reference/analysis-track.md §5.1 rules 8 and 9): a value a type
//! is taken from (TS-2), the fields a unit's entry initialises (TS-3,
//! CPP-1), the call that hands every parameter on (R-1) and the
//! arguments of a declaration the grammar reads as a prototype
//! (CPP-2). Each only adds reads: a finding lost, never one invented.

use super::build::{ADDRESS, Lowerer, PARAM, READ, STMT};
use crate::scan::ast::{ancestors, children, preorder};
use tree_sitter::Node;

impl Lowerer<'_> {
    /// The FlowSpec::type_reads nodes inside a name position, walked
    /// (rule 9, TS-2): `x` in `let y: typeof x` is read.
    pub(super) fn type_reads(&mut self, node: Node<'_>) {
        let kinds = &self.flow.type_reads;
        let found: Vec<Node<'_>> = preorder(node, |_| true, children)
            .into_iter()
            .filter(|n| self.is(kinds, *n))
            .collect();
        let outer = |n: &Node<'_>| !ancestors(*n).any(|a| found.iter().any(|f| f.id() == a.id()));
        let outermost: Vec<Node<'_>> = found.iter().copied().filter(outer).collect();
        for n in outermost {
            self.walk(n, &[]);
        }
    }

    /// A declared item's other parts — its type (TS-2: `let t: typeof
    /// x`) — read for their FlowSpec::type_reads nodes, before its
    /// initializer as the source writes them.
    pub(super) fn decl_types(&mut self, item: Node<'_>, others: &[&str]) {
        self.holder_type_reads(item);
        if self.flow.type_reads.is_empty() {
            return;
        }
        for part in self.at(item, "*", others) {
            self.type_reads(part);
        }
    }

    /// An item that pairs no initializer (C++ `std::array<int, n> a;`):
    /// its holder's type read, the item its one binder.
    pub(super) fn bare_item<'t>(&mut self, item: Node<'t>) -> Vec<Node<'t>> {
        self.holder_type_reads(item);
        vec![item]
    }

    /// The template argument lists in the type of the declaration
    /// holding an item (C++ `std::array<int, n> a;` reads `n`; the
    /// holder's type position is FlowSpec::scalars' `type`).
    fn holder_type_reads<'t>(&mut self, item: Node<'t>) {
        let flow = self.flow;
        let Some(holder) = item.parent().filter(|_| !flow.template_reads.is_empty()) else {
            return;
        };
        let lists = |n: Node<'t>| flow.template_reads.iter().any(|(k, _)| k == n.kind());
        for t in self.at(holder, &flow.scalars.r#type, &[]) {
            // the outermost lists: an inner one is read with its outer
            let below = |n: Node<'t>| match n.id() != t.id() && lists(n) {
                true => Vec::new(),
                false => children(n),
            };
            let found: Vec<Node<'t>> = preorder(t, |_| true, below);
            for n in found.into_iter().filter(|n| lists(*n)) {
                self.template_reads(n);
            }
        }
    }

    /// The unit's synthetic entry statement reading what its entry
    /// initialises (rule 9): a parameter that declares a field (TS-3)
    /// and a FlowSpec::head_reads child (CPP-1) — only when one is
    /// written.
    pub(super) fn entry_reads(&mut self, unit: Node<'_>) {
        let mut reads = Vec::new();
        for entry in self.param_entries(unit) {
            let field = self.flow.field_params.iter();
            if field
                .filter(|(k, _)| k == entry.kind())
                .any(|(_, mark)| self.marked(entry, mark))
            {
                reads.extend(self.entry_binders(entry));
            }
        }
        reads.extend(
            self.kids(unit)
                .into_iter()
                .filter(|c| self.is(&self.flow.head_reads, *c)),
        );
        let Some(first) = reads.first().copied() else {
            return;
        };
        let n = self.synth(None, STMT, first, "<synthetic:entry>");
        self.cur = Some(n);
        for r in reads {
            self.walk(r, &[]);
        }
    }

    /// A unit of a FlowSpec::exit_reads kind (R9d, a Java compact
    /// constructor) assigns its parameters to the record's fields when
    /// its body completes. Where the body ends in a plain statement —
    /// which completes, so the end is reached whenever that statement is
    /// — a synthetic last statement reads every parameter, and a store
    /// overwritten before it is still dead. Where it ends otherwise (a
    /// throw, an if, a loop: the end may be unreachable, and a synthetic
    /// statement there would be reported so), the parameters are
    /// address-taken instead.
    pub(super) fn exit_reads(&mut self, unit: Node<'_>) {
        if !self.is(&self.flow.exit_reads, unit) {
            return;
        }
        let params = (0..self.vars.len()).filter(|v| self.vars[*v].flags >> PARAM & 1 == 1);
        let params: Vec<usize> = params.collect();
        let completes = self
            .roots
            .last()
            .is_none_or(|r| self.nodes[*r].kind == STMT);
        if !completes {
            params
                .iter()
                .for_each(|v| self.vars[*v].flags |= 1 << ADDRESS);
            return;
        }
        let n = self.synth(None, STMT, unit, "<synthetic:exit>");
        self.cur = Some(n);
        params.iter().for_each(|v| self.access(*v, READ));
    }

    /// A dispatch call (rule 9, R-1): every parameter read here.
    pub(super) fn dispatch(&mut self, callee: &str) {
        if !self.flow.dispatch_calls.iter().any(|d| d == callee) {
            return;
        }
        for v in 0..self.vars.len() {
            if self.vars[v].flags >> PARAM & 1 == 1 {
                self.access(v, READ);
            }
        }
    }

    /// A declarator read as a prototype (ruling 7) whose parameter
    /// types name variables (CPP-2): each such name read.
    pub(super) fn prototype_args(&mut self, binder: Node<'_>) {
        let Some(list) = binder.child_by_field_name("parameters") else {
            return;
        };
        for n in preorder(list, |_| true, children) {
            if self.is(&self.flow.prototype_reads, n) {
                self.read_name(&self.text(n));
            }
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/flow/reads.rs"]
mod tests;
