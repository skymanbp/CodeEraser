//! What kinds 1-3 read of one file pair (plan v2.36 step 6): both sides
//! parsed once, their line roles (crate::cancel::lines), their units
//! over the one lowering each side gets (crate::cancel::shell), the
//! pair's one line diff (crate::cancel::delta) and, when the flow
//! judgment was asked, each side's flow findings (crate::cancel::flowed).

use super::delta::Delta;
use super::flowed::Findings;
use super::lines::Roles;
use super::shell::Units;
use super::spec::CancelSpec;
use crate::scan::lang::Lang;
use tree_sitter::Node;

/// One side of the pair.
pub struct Side<'t> {
    pub src: &'t [u8],
    pub root: Node<'t>,
    pub roles: &'t Roles,
    pub units: Option<&'t Units<'t>>,
}

impl<'t> Side<'t> {
    pub fn new(
        text: &'t str,
        tree: &'t tree_sitter::Tree,
        roles: &'t Roles,
        units: &'t Units<'t>,
    ) -> Side<'t> {
        Side {
            src: text.as_bytes(),
            root: tree.root_node(),
            roles,
            units: Some(units),
        }
    }
}

/// The pair kinds 1-3 read.
pub struct Ctx<'t> {
    pub lang: Lang,
    pub table: &'t CancelSpec,
    pub delta: &'t Delta,
    pub before: Side<'t>,
    pub after: Side<'t>,
    /// None = the flow judgment was not available: ways (u) and (d)
    /// measure nothing.
    pub flow: Option<&'t Findings>,
}

impl Ctx<'_> {
    /// The code tokens of the after lines given (0-based).
    pub fn after_tokens(&self, lines: &[usize]) -> u32 {
        lines
            .iter()
            .map(|&l| self.after.roles.code.get(l).copied().unwrap_or(0))
            .sum()
    }

    /// The after line is a kept code line.
    pub fn kept_code(&self, line: usize) -> bool {
        self.delta.is_kept(line) && self.after.roles.is_code(line)
    }

    /// The after line is an added code line.
    pub fn added_code(&self, line: usize) -> bool {
        self.after.roles.is_code(line) && self.delta.is_added(line)
    }

    /// A kind-3 row over a pair's two halves, `at` the line it names
    /// (0-based) and `first` the half whose code tokens it carries: how
    /// many halves stand on kept and on added lines. None when neither
    /// is added — the pair was there before the change.
    pub fn halves_row(
        &self,
        at: usize,
        first: Node<'_>,
        second: Node<'_>,
        extra: u32,
    ) -> Option<super::Row> {
        let new = [first, second]
            .iter()
            .filter(|n| self.delta.is_added(n.start_position().row))
            .count() as u32;
        if new == 0 {
            return None;
        }
        let mut r = super::Row::new(super::inverse::KIND, at + 1);
        r.tokens = super::lines::code_leaves(first, self.lang);
        r.old = 2 - new;
        r.new = new;
        r.extra = extra;
        let kept = [first, second].map(|n| n.start_position().row);
        r.reindented = kept
            .iter()
            .filter(|&&l| self.delta.is_kept(l))
            .all(|&l| self.delta.is_reindented(l))
            && new < 2;
        Some(r)
    }

    /// A kind-3 way's rows, novel by count over the whole file (ruling A2
    /// of step 6): for each folded key, as many rows as the after side
    /// holds more cancelling pairs than the before side, placed on the
    /// pairs with a half on an added line first. `after` is (key, line,
    /// first half, second half).
    pub fn surplus_rows(
        &self,
        before: Vec<String>,
        after: Vec<(String, usize, Node<'_>, Node<'_>)>,
        extra: u32,
    ) -> Vec<super::Row> {
        let mut left: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        for key in before {
            *left.entry(key).or_default() += 1;
        }
        let added = |&(_, _, a, b): &(String, usize, Node<'_>, Node<'_>)| {
            [a, b]
                .iter()
                .any(|n| self.delta.is_added(n.start_position().row))
        };
        let mut ordered: Vec<&(String, usize, Node<'_>, Node<'_>)> = after.iter().collect();
        ordered.sort_by_key(|p| !added(p));
        let mut chosen: Vec<&(String, usize, Node<'_>, Node<'_>)> = Vec::new();
        let mut seen: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        let total = |k: &str| after.iter().filter(|p| p.0 == k).count();
        for p in ordered {
            let surplus = total(&p.0).saturating_sub(left.get(&p.0).copied().unwrap_or(0));
            let n = seen.entry(p.0.as_str()).or_default();
            if *n < surplus {
                *n += 1;
                chosen.push(p);
            }
        }
        chosen.sort_by_key(|p| p.1);
        chosen
            .into_iter()
            .filter_map(|&(_, at, a, b)| self.halves_row(at, a, b, extra))
            .collect()
    }

    /// The smallest after-side node spanning the text of after lines
    /// `first..=last` (0-based) is broken (`broken`).
    pub fn broken_lines(&self, first: usize, last: usize) -> bool {
        let text = std::str::from_utf8(self.after.src).unwrap_or("");
        let lines: Vec<&str> = text.split('\n').collect();
        let col = |l: usize, end: bool| {
            let s = lines.get(l).copied().unwrap_or("");
            if end {
                s.trim_end().len()
            } else {
                s.len() - s.trim_start().len()
            }
        };
        let (from, to) = (
            tree_sitter::Point::new(first, col(first, false)),
            tree_sitter::Point::new(last, col(last, true)),
        );
        self.after
            .root
            .descendant_for_point_range(from, to)
            .is_some_and(broken)
    }
}

/// The node is, holds or stands under an ERROR or MISSING node (ruling
/// C6 of step 6): no kind 1-3 way reads it.
pub fn broken(node: Node<'_>) -> bool {
    node.has_error() || std::iter::successors(node.parent(), |n| n.parent()).any(|n| n.is_error())
}
