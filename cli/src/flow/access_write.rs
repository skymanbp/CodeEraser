//! The writes of one statement (plan v2.31 step 4 A2; §5.1 rule 9):
//! assignment rows read their value before writing the target,
//! updates read-write, macro and binder rows bind through the scope
//! stack, and a member, index or deref target reads its base. A store
//! whose value flows on is read right after it (R13, value.rs).

use super::build::{Lowerer, RW, WRITE};
use super::rows::Mode;
use tree_sitter::Node;

/// The `{name}` pieces of a string: a run of name characters right
/// after a `{` that opens a field. Braces pair left to right the way
/// the formatters read them — `{{` is one literal brace — so `{{{x}}}`
/// is a literal `{`, the field `x`, a literal `}` (v2.35 V9, R3-41: a
/// rule that skipped every `{` beside another lost that read).
pub(super) fn braced(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    super::format::each_field(text, |rest| {
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.')
            .collect();
        if name.starts_with(|c: char| c.is_alphabetic() || c == '_') {
            out.push(name);
        }
        Some(0)
    });
    out
}

impl Lowerer<'_> {
    /// An assignment row: the value read, then the target written.
    pub(super) fn assign(&mut self, node: Node<'_>, excl: &[usize]) -> bool {
        let row = (self.flow.assigns.iter()).find(|a| super::at::fits(node, &a.kind, &a.op));
        let Some(row) = row else { return false };
        let others = [row.left.as_str(), row.right.as_str()];
        for r in self.at(node, &row.right, &others) {
            self.walk(r, excl);
        }
        let mode = match row.mode {
            Mode::Write => WRITE,
            Mode::ReadWrite => RW,
            Mode::Outer => return true,
        };
        let targets = self.at(node, &row.left, &others);
        self.store(node, &targets, mode);
        true
    }

    pub(super) fn update(&mut self, node: Node<'_>) -> bool {
        let Some(targets) = self.row_at(&self.flow.update_kinds, node) else {
            return false;
        };
        self.store(node, &targets, RW);
        true
    }

    /// The nodes at the position a (kind, position) table gives `node`'s
    /// kind, or None when no row names it.
    fn row_at<'t>(&self, rows: &[(String, String)], node: Node<'t>) -> Option<Vec<Node<'t>>> {
        let (_, pos) = rows.iter().find(|(k, _)| k == node.kind())?;
        Some(self.at(node, pos, &[]))
    }

    /// The targets written, then the value stored read where `node`
    /// hands it to a use (R13, value.rs).
    fn store(&mut self, node: Node<'_>, targets: &[Node<'_>], mode: i64) {
        for &t in targets {
            self.target(t, mode);
        }
        self.stored_value(node, targets);
    }

    /// A macro call: every name in its arguments read, and every name
    /// a placeholder of a string there reads (rule 9, format.rs).
    pub(super) fn macro_(&mut self, node: Node<'_>) -> bool {
        let Some(row) = self.flow.macros.iter().find(|m| m.kind == node.kind()) else {
            return false;
        };
        for args in self.at(node, &row.args, &[]) {
            for n in crate::scan::ast::preorder(args, |_| true, crate::scan::ast::children) {
                if self.is(&self.flow.ident_kinds, n) {
                    self.read_name(&self.text(n));
                } else if self.is(&row.strings, n) {
                    for name in super::format::format_names(&self.text(n)) {
                        self.read_name(&name);
                    }
                }
            }
        }
        true
    }

    /// An expression that binds (Rust `let` in a condition, Java
    /// `instanceof T t`): the rest read, then the pattern's names
    /// declared and written here, in the branch scope when one is set.
    pub(super) fn binder(&mut self, node: Node<'_>, excl: &[usize]) -> bool {
        let Some(patterns) = self.row_at(&self.flow.pattern_binders, node) else {
            return false;
        };
        let mut skip: Vec<usize> = patterns.iter().map(|n| n.id()).collect();
        skip.extend_from_slice(excl);
        for c in self.kids(node) {
            self.walk(c, &skip);
        }
        let branch = self.is(&self.flow.branch_binders, node);
        let idx = if branch { self.binder_scope } else { None }.unwrap_or(self.stmt_scope);
        let idx = if self.flow.scoping == super::rows::Scope::Function {
            0
        } else {
            idx
        };
        for p in patterns {
            self.bind(p, super::scope::Bind::local(idx, true), excl);
        }
        true
    }

    /// A write target (rule 9): a name written (declared first where a
    /// first write declares), a pattern's names each, a member / index /
    /// deref target read.
    pub(super) fn target(&mut self, node: Node<'_>, mode: i64) {
        let mut parts = Vec::new();
        self.target_parts(node, &mut parts);
        for (part, name) in parts {
            if name {
                self.name_target(part, mode);
            } else {
                self.walk(part, &[]);
            }
        }
    }

    /// A target's parts in source order: each name it writes (`true`:
    /// itself, or a pattern's names but its name positions) and each
    /// node it reads (`false`: a member, index or deref target).
    pub(super) fn target_parts<'t>(&self, node: Node<'t>, out: &mut Vec<(Node<'t>, bool)>) {
        let f = self.flow;
        if self.is(&f.ident_kinds, node) || self.is(&f.pattern_idents, node) {
            out.push((node, true));
        } else if self.is(&f.pattern_kinds, node) {
            let skip = self.name_positions(node);
            let kids = self.kids(node).into_iter();
            kids.filter(|c| !skip.contains(&c.id()))
                .for_each(|c| self.target_parts(c, out));
        } else {
            out.push((node, false));
        }
    }

    /// A name written: no local under a local-only scope or for a
    /// discard name; a write in a conditional position a read-write; a
    /// first write declares where the language says so (rule 8).
    fn name_target(&mut self, node: Node<'_>, mode: i64) {
        let f = self.flow;
        let name = self.text(node);
        if self.local_only || f.discard_names.contains(&name) {
            return;
        }
        let mode = if self.cond && mode == WRITE { RW } else { mode };
        let v = match self.resolve(&name) {
            Some(v) => Some(v),
            None if f.first_write_declares => self.declare_in(&name, 0, super::at::place(node)),
            None => None,
        };
        if let Some(v) = v {
            self.access(v, mode);
            if self.in_args {
                self.vars[v].flags |= 1 << super::build::ADDRESS;
            }
        }
    }
}
