//! Variables the lowering cannot see the calls of (the flow-macro lane,
//! rulings R5 and R8; §5.1 rule 10). A C++ variable of a class type runs
//! its constructor, assignment operator and destructor — calls the
//! graph does not hold — so only a declaration that shows a scalar type
//! is judged; every other variable is address-taken (exempt from every
//! finding). A Lua `<close>` local runs `__close` at its scope's exit
//! the same way. Read after the unit is lowered, by each variable's
//! binder at its place.

use super::build::{ADDRESS, Lowerer};
use super::rows::{Kinds, Pairs, rows};
use crate::scan::ast::{ancestors, children, preorder};
use tree_sitter::{Node, Point};

rows! {
    /// Which declarations show a scalar type (R5). An empty `types`
    /// judges every variable.
    Scalars {
        /// Type kinds that are scalar (`int`, `unsigned long`).
        types: Kinds,
        /// Names whose `std::` spelling is scalar: the ones the grammar
        /// reads as a `types` kind unqualified.
        std: Kinds,
        /// Declarators whose binder holds an address, whatever it
        /// points at.
        pointers: Kinds,
        /// (kind, token) of a placeholder type (`auto`), scalar with a
        /// `literals` initializer.
        placeholder: Pairs,
        literals: Kinds,
        /// A binder under one of these, before the nearest block, is
        /// never judged (range-for targets, catch parameters,
        /// structured bindings).
        never: Kinds,
        /// The holder's type.
        r#type,
        /// A declarator's initializer.
        value,
    }
}

impl Lowerer<'_> {
    /// Every variable of the unit whose declaration shows no scalar
    /// type (R5) or carries a taken attribute (R8) is address-taken.
    pub(super) fn typed_taken(&mut self, unit: Node<'_>) {
        let f = self.flow;
        if f.scalars.types.is_empty() && f.taken_attributes.is_empty() {
            return;
        }
        for v in 0..self.vars.len() {
            let taken = match self.binder_of(unit, v) {
                Some(b) => !self.shows_scalar(b, unit) || self.attributed(b),
                None => !f.scalars.types.is_empty(),
            };
            if taken {
                self.vars[v].flags |= 1 << ADDRESS;
            }
        }
    }

    /// The name node a variable was declared by, at its place in the
    /// unit (None: the place holds no name of the table's kinds).
    pub(super) fn binder_of<'t>(&self, unit: Node<'t>, v: usize) -> Option<Node<'t>> {
        let (line, col) = self.vars[v].at;
        let p = Point::new(line as usize - 1, col as usize - 1);
        let binder = unit.descendant_for_point_range(p, p);
        binder.filter(|b| self.is(&self.flow.ident_kinds, *b))
    }

    /// R5: the binder's declaration shows a scalar type (every one does
    /// where the table names none).
    fn shows_scalar(&self, binder: Node<'_>, unit: Node<'_>) -> bool {
        let s = &self.flow.scalars;
        if s.types.is_empty() {
            return true;
        }
        let (mut pointer, mut holder) = (false, None);
        for a in ancestors(binder) {
            if a.id() == unit.id() || self.is(&self.flow.block_kinds, a) {
                break;
            }
            if self.is(&s.never, a) {
                return false;
            }
            if holder.is_none() {
                pointer |= self.is(&s.pointers, a);
                holder = self.at(a, &s.r#type, &[]).first().copied();
            }
        }
        pointer || holder.is_some_and(|t| self.scalar_type(t, binder))
    }

    /// A type node that is scalar: a `types` kind, a `std::` scalar
    /// name, or a placeholder whose initializer is a literal.
    fn scalar_type(&self, t: Node<'_>, binder: Node<'_>) -> bool {
        let s = &self.flow.scalars;
        if self.is(&s.types, t) {
            return true;
        }
        let text = self.text(t);
        let name = text.trim_start_matches("::").strip_prefix("std::");
        if name.is_some_and(|n| s.std.iter().any(|x| x == n)) {
            return true;
        }
        let placeholder = s
            .placeholder
            .iter()
            .any(|(k, token)| t.kind() == k && crate::scan::ast::has_child(t, &[token.as_str()]));
        placeholder && self.literal_init(binder)
    }

    /// The binder's initializer is one of the `literals`.
    fn literal_init(&self, binder: Node<'_>) -> bool {
        let s = &self.flow.scalars;
        ancestors(binder)
            .find_map(|a| self.at(a, &s.value, &[]).first().copied())
            .is_some_and(|v| self.is(&s.literals, v))
    }

    /// R8: the binder is followed by a FlowSpec::taken_attributes node
    /// spelling its word (`local x <close>`), or its list opens with one
    /// (`local <close> x`: a leading attribute holds for every name).
    fn attributed(&self, binder: Node<'_>) -> bool {
        let lead = binder.parent().and_then(|p| p.named_child(0));
        let lead = lead.filter(|l| l.id() != binder.id());
        [binder.next_named_sibling(), lead]
            .into_iter()
            .flatten()
            .any(|a| self.taken_attribute(a))
    }

    /// A FlowSpec::taken_attributes node spelling its word.
    fn taken_attribute(&self, a: Node<'_>) -> bool {
        self.flow.taken_attributes.iter().any(|(kind, word)| {
            a.kind() == kind
                && preorder(a, |_| true, children)
                    .into_iter()
                    .any(|n| n.child_count() == 0 && self.text(n) == *word)
        })
    }
}
