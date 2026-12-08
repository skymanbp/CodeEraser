//! Kind 0 `commented` (plan v2.36 step 5; design booklet
//! docs/reference/residue-track.md §5): a code line became an inert line
//! with the same text. A before line b corresponds to an after line a in
//! one of two ways, both read off the four-class family's one line diff
//! (crate::fourclass::changed and its kept alignment):
//! - (u) wrapped: the diff keeps b as a, b is CODE before and a INERT
//!   after (a comment or an inert string now holds the unchanged line);
//! - (l) leader: b is removed and a added in the same hunk, a is INERT
//!   inside a comment, and a's text without its comment leader
//!   (crate::scan::leader::body) folds to b's. One-to-one, the first
//!   unmatched a in line order; a match in another hunk is counted
//!   `far`, never a candidate.
//!
//! A candidate is a maximal run of after lines, blank lines skipped,
//! each corresponding to a CODE before line; its row carries the before
//! lines' tokens, the lines each way matched and the largest line.

use super::lines::Roles;
use super::{KIND_COMMENTED, Measured, Row};
use crate::scan::lang::Lang;

/// One side of the pair: its text, lines and their roles.
pub struct Side<'a> {
    pub text: &'a str,
    pub lines: Vec<&'a str>,
    pub roles: Roles,
}

impl<'a> Side<'a> {
    /// A side over its parsed tree.
    pub fn new(text: &'a str, root: tree_sitter::Node<'_>, lang: Lang) -> Side<'a> {
        Side {
            text,
            lines: text.lines().collect(),
            roles: Roles::of(root, text, lang),
        }
    }
}

/// Which way an after line corresponds to its before line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Wrapped,
    Leader,
}

/// The kind-0 rows of one file pair; a bounded (degraded) diff yields
/// none and is counted.
pub fn rows(before: &Side<'_>, after: &Side<'_>, lang: Lang, near: &mut Measured) -> Vec<Row> {
    let (changed, degraded) = crate::fourclass::changed(before.text, after.text);
    if degraded {
        near.degraded += 1;
        return Vec::new();
    }
    let kept = changed.kept(before.lines.len(), after.lines.len());
    let mut corr: Vec<Option<(usize, Way)>> = vec![None; after.lines.len()];
    for &(b, a) in &kept {
        if before.roles.is_code(b - 1) && after.roles.is_inert(a - 1) {
            corr[a - 1] = Some((b - 1, Way::Wrapped));
        }
    }
    let pair = Pair {
        before,
        after,
        lang,
    };
    pair.leader_matches(&changed, &Hunks::new(&kept, before, after), &mut corr, near);
    runs(before, after, &corr)
}

/// The two sides of one file and its language.
struct Pair<'s, 'a> {
    before: &'s Side<'a>,
    after: &'s Side<'a>,
    lang: Lang,
}

/// The hunk of each changed line: the number of unchanged non-blank
/// lines before it on its own side (a hunk ends at one).
struct Hunks {
    before: Vec<usize>,
    after: Vec<usize>,
}

impl Hunks {
    fn new(kept: &[(usize, usize)], before: &Side<'_>, after: &Side<'_>) -> Hunks {
        let fences: Vec<(usize, usize)> = kept
            .iter()
            .copied()
            .filter(|&(b, _)| !before.roles.blank[b - 1])
            .collect();
        // both sides of the kept pairs ascend, so one sweep per side
        let count = |n: usize, side: fn(&(usize, usize)) -> usize| -> Vec<usize> {
            let mut passed = 0;
            (1..=n)
                .map(|l| {
                    while passed < fences.len() && side(&fences[passed]) < l {
                        passed += 1;
                    }
                    passed
                })
                .collect()
        };
        Hunks {
            before: count(before.lines.len(), |f| f.0),
            after: count(after.lines.len(), |f| f.1),
        }
    }
}

/// Whitespace folded: split on whitespace, joined with one space.
fn fold(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Pair<'_, '_> {
    /// The added comment lines, each with its text less its leader,
    /// folded.
    fn comment_bodies(&self, changed: &crate::fourclass::ChangedLines) -> Vec<(usize, String)> {
        let (after, lang) = (self.after, self.lang);
        let body = |a: usize| fold(crate::scan::leader::body(lang, after.lines[a], true));
        let comments = changed.added.iter().map(|&a| a - 1);
        comments
            .filter(|&a| after.roles.in_comment(a))
            .map(|a| (a, body(a)))
            .collect()
    }

    /// The (l) way: each removed CODE line, in line order, takes the
    /// first unmatched added comment line of its hunk whose leader-less
    /// text folds to its own; with none there, a same-text comment line
    /// in another hunk counts `far` (one in its own hunk already taken
    /// does not).
    fn leader_matches(
        &self,
        changed: &crate::fourclass::ChangedLines,
        hunks: &Hunks,
        corr: &mut [Option<(usize, Way)>],
        near: &mut Measured,
    ) {
        let bodies = self.comment_bodies(changed);
        for b in changed.removed.iter().map(|&b| b - 1) {
            if !self.before.roles.is_code(b) {
                continue;
            }
            let text = fold(self.before.lines[b]);
            let same = |&&(a, ref body): &&(usize, String)| *body == text && corr[a].is_none();
            let here = bodies
                .iter()
                .filter(same)
                .find(|(a, _)| hunks.after[*a] == hunks.before[b]);
            match here {
                Some(&(a, _)) => corr[a] = Some((b, Way::Leader)),
                None if bodies
                    .iter()
                    .any(|(a, body)| *body == text && hunks.after[*a] != hunks.before[b]) =>
                {
                    near.far += 1
                }
                None => {}
            }
        }
    }
}

/// The candidate runs: maximal runs of corresponding after lines with
/// only blank lines between them.
fn runs(before: &Side<'_>, after: &Side<'_>, corr: &[Option<(usize, Way)>]) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    let mut open = false;
    for (a, slot) in corr.iter().enumerate() {
        match slot {
            Some((b, way)) => {
                if !open {
                    out.push(Row::new(KIND_COMMENTED, a + 1));
                    open = true;
                }
                let row = out.last_mut().expect("a run is open");
                let tokens = before.roles.code[*b];
                row.tokens += tokens;
                row.extra = row.extra.max(tokens);
                match way {
                    Way::Wrapped => row.old += 1,
                    Way::Leader => row.new += 1,
                }
            }
            None if after.roles.blank[a] => {}
            None => open = false,
        }
    }
    out
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/commented.rs"]
mod tests;
