//! The line roles of one side of a file (plan v2.36 step 5; design
//! booklet docs/reference/residue-track.md §5): which lines carry code
//! and how much, and which lie inside a comment node or an inert string
//! — a string literal that is a whole statement (the cancel table's `inert_string`).
//! A leaf token is CODE where it starts, unless a comment or an inert
//! string holds it; a line is INERT when it is not blank, carries no
//! code and lies inside one of them. A line an ERROR or MISSING node
//! covers did not parse and has no role at all (part C, C3): a text cut
//! inside a string or a comment parses differently on each side, so no
//! correspondence may go through it. CST facts only: what counts as a
//! disabled line is CE.Cancel's floors.

use crate::scan::lang::Lang;
use crate::scan::spec::spec;
use tree_sitter::Node;

/// One side's roles, indexed by 0-based line.
pub struct Roles {
    /// The code leaves starting on each line.
    pub code: Vec<u32>,
    /// The line lies inside a comment node.
    pub comment: Vec<bool>,
    /// The line lies inside an inert string.
    pub string: Vec<bool>,
    /// An ERROR or MISSING node covers the line.
    pub broken: Vec<bool>,
    /// The line holds only whitespace.
    pub blank: Vec<bool>,
}

/// What `visit` hands over: a node a comment, an inert string or a
/// parse error holds whole (not entered), or a leaf outside them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    Comment,
    Str,
    Broken,
    Leaf,
}

impl Roles {
    /// The roles of `text` over its parsed tree.
    pub fn of(root: Node<'_>, text: &str, lang: Lang) -> Roles {
        let lines: Vec<&str> = text.lines().collect();
        let n = lines.len();
        let mut roles = Roles {
            code: vec![0; n],
            comment: vec![false; n],
            string: vec![false; n],
            broken: vec![false; n],
            blank: lines.iter().map(|l| l.trim().is_empty()).collect(),
        };
        visit(root, lang, |node, seen| match seen {
            Seen::Comment => cover(&mut roles.comment, node),
            Seen::Str => cover(&mut roles.string, node),
            Seen::Broken => cover(&mut roles.broken, node),
            Seen::Leaf => roles.leaf(node),
        });
        roles
    }

    fn leaf(&mut self, node: Node<'_>) {
        let row = node.start_position().row;
        if node.start_byte() < node.end_byte() && row < self.code.len() {
            self.code[row] += 1;
        }
    }

    /// The line carries code.
    pub fn is_code(&self, line: usize) -> bool {
        self.code.get(line).is_some_and(|&c| c > 0) && !self.broken[line]
    }

    /// The line is INERT: not blank, no code, inside a comment or an
    /// inert string, and parsed.
    pub fn is_inert(&self, line: usize) -> bool {
        line < self.code.len()
            && !self.blank[line]
            && !self.broken[line]
            && self.code[line] == 0
            && (self.comment[line] || self.string[line])
    }

    /// The line is INERT inside a comment node.
    pub fn in_comment(&self, line: usize) -> bool {
        self.is_inert(line) && self.comment[line]
    }

    /// Some non-blank line lost its role to a parse error.
    pub fn dropped(&self) -> bool {
        self.broken
            .iter()
            .zip(&self.blank)
            .any(|(&b, &blank)| b && !blank)
    }
}

/// Marks the lines a node occupies.
fn cover(marks: &mut [bool], node: Node<'_>) {
    let (first, last) = (node.start_position().row, last_row(node));
    for row in first..=last.min(marks.len().saturating_sub(1)) {
        marks[row] = true;
    }
}

/// Whether a comment (`Some(true)`) or an inert string (`Some(false)`)
/// holds this node whole; `None` = neither.
pub fn held(node: Node<'_>, lang: Lang) -> Option<bool> {
    let scan = spec(lang);
    if scan.comment_kinds.contains(&node.kind()) {
        return Some(true);
    }
    inert_string(node, lang).then_some(false)
}

/// A string literal that is a whole statement (the cancel table's
/// `inert_string`, cancel/spec.rs).
pub fn inert_string(node: Node<'_>, lang: Lang) -> bool {
    let parent = node.parent().map(|p| p.kind());
    super::spec::spec(lang).is_some_and(|t| {
        (t.inert_string.iter()).any(|(holder, kind)| node.kind() == kind && parent == Some(holder))
    })
}

/// The code leaves under `node`: the leaves no comment or inert string
/// holds (a body's tokens, crate::cancel::shell; a unit with a parse
/// error is never measured).
pub fn code_leaves(node: Node<'_>, lang: Lang) -> u32 {
    let mut count = 0;
    visit(node, lang, |n, seen| {
        count += u32::from(seen == Seen::Leaf && n.start_byte() < n.end_byte());
    });
    count
}

/// Every node under `root` a comment, an inert string or a parse error
/// holds whole, and every leaf outside them, in no particular order.
fn visit<'t>(root: Node<'t>, lang: Lang, mut f: impl FnMut(Node<'t>, Seen)) {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let seen = match held(node, lang) {
            Some(true) => Seen::Comment,
            Some(false) => Seen::Str,
            None if node.is_error() || node.is_missing() => Seen::Broken,
            None if node.child_count() == 0 => Seen::Leaf,
            None => {
                stack.extend(crate::scan::ast::children(node));
                continue;
            }
        };
        f(node, seen);
    }
}

/// The last line a node occupies: a node ending at column 0 of a later
/// line (a line comment that swallows its newline) ends on the line
/// before.
fn last_row(node: Node<'_>) -> usize {
    let (start, end) = (node.start_position(), node.end_position());
    if end.column == 0 && end.row > start.row {
        end.row - 1
    } else {
        end.row
    }
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/lines.rs"]
mod tests;
