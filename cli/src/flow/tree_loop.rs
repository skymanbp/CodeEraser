//! Loops (plan v2.31 step 4 A2; §5.1 rules 2, 4, 5 and 8): the head's
//! accesses on the loop node, the target on a synthetic first child
//! (R10), the body, then the update label a C-style for's continues
//! reach; a constant condition infinite; a post-test loop's test
//! after its body (R14).

use super::build::{
    BLOCK, BREAK, EMPTY, IF, INFINITE, LABEL, LOOP, Lowerer, R, STMT, SYNTHETIC, WRITE,
};
use super::rows::{Loop, Scope};
use super::scope::Bind;
use super::tree_jumps::FrameKind;
use tree_sitter::Node;

impl Lowerer<'_> {
    fn loop_row<'t>(&self, node: Node<'t>) -> Option<(&'static Loop, Node<'t>)> {
        let f: &'static super::spec::FlowSpec = self.flow;
        f.loops
            .iter()
            .filter(|l| l.kind == node.kind())
            .find_map(|row| {
                if row.header.is_empty() {
                    return Some((row, node));
                }
                let others = [row.body.as_str(), row.r#else.as_str()];
                self.at(node, &row.header, &others)
                    .into_iter()
                    .next()
                    .map(|h| (row, h))
            })
    }

    /// A loop (rules 2, 4, 5 and 8): the init before it in a scope
    /// wrapping both, the head on the loop node, the body, the update
    /// label a C-style for's continues reach, Python's else after it;
    /// a post-test loop's head is its test after the body (R14).
    pub(super) fn loop_(&mut self, node: Node<'_>, parent: Option<usize>) -> R {
        let Some((row, holder)) = self.loop_row(node) else {
            self.plain(node, parent);
            return Ok(());
        };
        let head = [&row.cond, &row.init, &row.update, &row.target, &row.iter].map(String::as_str);
        let pick = |me: &Self, pos: &str| {
            let found = me.at(holder, pos, &head);
            found
                .into_iter()
                .filter(|n| !me.spells_nothing(*n))
                .collect::<Vec<_>>()
        };
        let conds = pick(self, &row.cond);
        let updates = pick(self, &row.update);
        let wrap = self.push_scope();
        self.stmts(&pick(self, &row.init), parent)?;
        let n = self.add(parent, LOOP, node);
        self.open_frame(node, n, FrameKind::Loop);
        let elses = self.loop_labels(node, row, &updates);
        let (targets, iters) = (pick(self, &row.target), pick(self, &row.iter));
        if row.body_first || self.infinite(row, &conds, &iters) {
            self.flag(n, INFINITE);
        }
        let own = self.push_scope();
        self.cur = Some(n);
        let was = self.binder_scope.replace(own);
        if !row.body_first {
            conds.iter().for_each(|c| self.head(*c));
        }
        iters.iter().for_each(|i| self.walk(*i, &[]));
        self.loop_target(row, &targets, &iters, n);
        let bodies = self.at(node, &row.body, &[row.r#else.as_str()]);
        match row.body_first {
            true => self.post_test(&bodies, n, node, (row, &conds))?,
            false => self.branch(&bodies, n, node)?,
        }
        self.binder_scope = was;
        let frame = self.frames.last().expect("the loop's frame");
        if let Some(l) = frame.continue_to {
            self.attach(Some(n), l);
            self.stmts(&updates, Some(l))?;
        }
        let frame = self.frames.pop().expect("the loop's frame");
        self.scopes.truncate(own);
        self.loop_else(elses.first().copied(), frame.break_to, parent)?;
        self.scopes.truncate(wrap);
        Ok(())
    }

    /// The loop frame's two synthetic labels, detached until placed: the
    /// update's (a continue's target) and Python's else's (a break's).
    fn loop_labels<'t>(
        &mut self,
        node: Node<'t>,
        row: &Loop,
        updates: &[Node<'_>],
    ) -> Vec<Node<'t>> {
        let frame = self.frames.len() - 1;
        if let Some(u) = updates.first() {
            self.frames[frame].continue_to = Some(self.detached(LABEL, *u, "<synthetic:continue>"));
        }
        let elses = self.at(node, &row.r#else, &[row.body.as_str()]);
        if let Some(e) = elses.first() {
            self.frames[frame].break_to = Some(self.detached(LABEL, *e, "<synthetic:else-label>"));
        }
        elses
    }

    /// No condition and no iteration, or a constant one (rule 5).
    fn infinite(&self, row: &Loop, conds: &[Node<'_>], iters: &[Node<'_>]) -> bool {
        match row.until {
            true => conds.iter().any(|c| self.constant(*c, false)),
            false => {
                (conds.is_empty() && iters.is_empty())
                    || conds.iter().any(|c| self.constant(*c, true))
            }
        }
    }

    /// Python's for/while else: its body after the loop, then the label
    /// a break inside the loop reaches, past the else.
    fn loop_else(&mut self, e: Option<Node<'_>>, label: Option<usize>, parent: Option<usize>) -> R {
        let (Some(e), Some(l)) = (e, label) else {
            return Ok(());
        };
        self.else_part(e, parent)?;
        self.attach(parent, l);
        Ok(())
    }

    /// A post-test loop (R14: do-while, repeat): the body runs first;
    /// the loop node reads nothing and never leaves on its own (INFINITE);
    /// after the body a synthetic continue label — a `continue` goes
    /// there — holds the test, read from inside the body's scope, where
    /// Lua's `until` sees the body's locals; its exit is a synthetic
    /// break past the loop, so no path skips the body.
    fn post_test(
        &mut self,
        bodies: &[Node<'_>],
        n: usize,
        node: Node<'_>,
        (row, conds): (&Loop, &[Node<'_>]),
    ) -> R {
        let at = conds.first().copied().unwrap_or(node);
        let test = self.detached(LABEL, at, "<synthetic:continue>");
        self.frames
            .last_mut()
            .expect("the loop's frame")
            .continue_to = Some(test);
        let b = match bodies {
            [only] if self.is(&self.flow.block_kinds, *only) => self.add(Some(n), BLOCK, *only),
            _ => self.synth(Some(n), BLOCK, node, "<synthetic:block>"),
        };
        let inner = self.push_scope();
        let stmts: Vec<Node<'_>> = match bodies {
            [only] if self.is(&self.flow.block_kinds, *only) => self.kids(*only),
            _ => bodies.to_vec(),
        };
        self.stmts(&stmts, Some(b))?;
        if self.nodes[b].children.is_empty() {
            self.flag(b, EMPTY);
        }
        self.attach(Some(n), test);
        self.test(row, conds, (n, test), at);
        // placed here, after the body: the loop's own update step must not place it again
        self.frames
            .last_mut()
            .expect("the loop's frame")
            .continue_to = None;
        self.scopes.truncate(inner);
        Ok(())
    }

    /// The test of a post-test loop under its label: a condition that
    /// always leaves (`while (0)`, `until true`) is the exit itself; one
    /// that never leaves is a statement reading its names, holding no
    /// exit; both stand for no code of their own (SYNTHETIC, so an
    /// unreachable run never starts or ends at one). Any other condition
    /// is an if with the condition's own text, real code, whose branch
    /// is the exit.
    fn test(&mut self, row: &Loop, conds: &[Node<'_>], (n, label): (usize, usize), at: Node<'_>) {
        let zero = |me: &Self, leaf: Node<'_>| me.number_truth(leaf) == Some(false);
        let leaves = conds.iter().any(|c| match row.until {
            true => self.constant(*c, true),
            false => self.constant(*c, false) || self.through_wrappers(*c, &zero),
        });
        if leaves {
            self.exit(label, n, at);
            return;
        }
        if conds.iter().any(|c| self.constant(*c, !row.until)) {
            let t = self.synth(Some(label), STMT, at, "<synthetic:test>");
            self.flag(t, SYNTHETIC);
            self.cur = Some(t);
            conds.iter().for_each(|c| self.head(*c));
            return;
        }
        let t = self.add(Some(label), IF, at);
        self.cur = Some(t);
        conds.iter().for_each(|c| self.head(*c));
        self.exit(t, n, at);
    }

    /// A post-test loop's exit: a synthetic break past loop `n`.
    fn exit(&mut self, parent: usize, n: usize, at: Node<'_>) {
        let exit = self.synth(Some(parent), BREAK, at, "<synthetic:exit>");
        self.flag(exit, SYNTHETIC);
        self.nodes[exit].aux = Some(n);
    }

    /// The loop's target, written each round (rule 8): declared where a
    /// marker token says so or the row declares, else written — on a
    /// synthetic first child of the loop (R10), so a round that does not
    /// run leaves the target as it was: the loop's own node, which the
    /// exit path passes too, holds only the head's reads.
    fn loop_target(&mut self, row: &Loop, targets: &[Node<'_>], iters: &[Node<'_>], n: usize) {
        let Some(holder) = targets.first().and_then(|t| t.parent()) else {
            return;
        };
        let t = self.synth(Some(n), STMT, holder, "<synthetic:target>");
        self.cur = Some(t);
        let marked = row
            .marker
            .iter()
            .find(|(tok, _)| crate::scan::ast::has_child(holder, &[tok]));
        let declare = match (row.marker.is_empty(), marked) {
            (false, Some((_, scope))) => Some(self.scope_for(*scope)),
            (false, None) => None,
            (true, _) if self.flow.first_write_declares => None,
            (true, _) => Some(self.scope_for(Scope::Block)),
        };
        for t in targets {
            if self.holds_kind(*t, &self.flow.ref_binding_kinds) {
                iters.iter().for_each(|i| self.address_mark(*i));
            }
            match declare {
                Some(idx) => self.bind(*t, Bind::local(idx, true), &[]),
                None => self.target(*t, WRITE),
            }
        }
    }

    /// A literal a loop condition cannot change (rule 5): read through
    /// the condition wrappers, true or (for `until`) false.
    fn constant(&self, node: Node<'_>, truth: bool) -> bool {
        self.through_wrappers(node, &|me: &Self, leaf: Node<'_>| me.literal(leaf, truth))
    }

    /// `test` of the condition's one leaf, read through the condition
    /// wrappers (a parenthesis, a wrapper holding no init).
    fn through_wrappers(&self, node: Node<'_>, test: &dyn Fn(&Self, Node<'_>) -> bool) -> bool {
        let wrapper = (self.flow.cond_wrappers.iter()).find(|(k, _, _)| k == node.kind());
        let Some((_, value, init)) = wrapper else {
            return test(self, node);
        };
        let inner = self.at(node, value, &[init.as_str()]);
        self.at(node, init, &[value.as_str()]).is_empty()
            && matches!(inner[..], [one] if self.through_wrappers(one, test))
    }

    /// A true or false literal, or (true) a number literal number_truth
    /// reads as true.
    fn literal(&self, node: Node<'_>, truth: bool) -> bool {
        let table = if truth {
            &self.flow.const_true
        } else {
            &self.flow.const_false
        };
        let literal = table
            .iter()
            .any(|(kind, tok)| super::at::fits(node, kind, tok));
        literal || (truth && self.number_truth(node) == Some(true))
    }

    /// A number literal's truth (rule 5), the one reading both tests use:
    /// its whole text ASCII digits, true with one not `0`, false with
    /// every one `0`; any other spelling (`1u`, `0x10`, `1.0`, `0e5`) is
    /// neither and takes the general shape.
    fn number_truth(&self, node: Node<'_>) -> Option<bool> {
        let text = self.text(node);
        let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        (digits && self.is(&self.flow.int_kinds, node)).then(|| text.bytes().any(|b| b != b'0'))
    }
}
