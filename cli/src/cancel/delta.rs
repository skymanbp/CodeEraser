//! Which lines of a file pair a change kept and which it added (plan
//! v2.36 step 6; design booklet docs/reference/residue-track.md §5): the
//! four-class family's one line diff (crate::fourclass::changed) read
//! once per pair for every kind, with its hunks. For kinds 1-3 a line is
//! KEPT when the diff maps it unchanged (`ChangedLines::kept`), or when
//! it was only re-indented — an added line equal, leading whitespace
//! trimmed, to a removed line of the same hunk (one-to-one, the first
//! unmatched in line order; ruling A1 of step 6). ADDED otherwise. Kind
//! 0 reads the exact kept pairs and the hunks (its own leader way).
//! 0-based lines.

use crate::fourclass::ChangedLines;

pub struct Delta {
    pub changed: ChangedLines,
    /// The 1-based (before, after) pairs the diff keeps.
    pub kept: Vec<(usize, usize)>,
    pub hunks: Hunks,
    /// Each after line's kept before line, None = added.
    after_to_before: Vec<Option<usize>>,
    /// Each after line was kept only as a re-indented line.
    reindented: Vec<bool>,
}

/// The hunk of each line: the number of unchanged non-blank lines before
/// it on its own side (a hunk ends at one).
pub struct Hunks {
    pub before: Vec<usize>,
    pub after: Vec<usize>,
}

impl Delta {
    /// The pair's delta; None when the diff was bounded (degraded).
    pub fn of(before: &str, after: &str) -> Option<Delta> {
        let (changed, degraded) = crate::fourclass::changed(before, after);
        if degraded {
            return None;
        }
        let (b, a): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
        let kept = changed.kept(b.len(), a.len());
        let hunks = Hunks::new(&kept, &b, a.len());
        let mut after_to_before = vec![None; a.len()];
        for &(bl, al) in &kept {
            after_to_before[al - 1] = Some(bl - 1);
        }
        let mut reindented = vec![false; a.len()];
        let mut taken = vec![false; b.len()];
        for al in changed.added.iter().map(|&l| l - 1) {
            let text = a[al].trim_start();
            let same = |&bl: &usize| {
                !taken[bl] && hunks.before[bl] == hunks.after[al] && b[bl].trim_start() == text
            };
            if text.is_empty() {
                continue;
            }
            if let Some(bl) = changed.removed.iter().map(|&l| l - 1).find(same) {
                taken[bl] = true;
                after_to_before[al] = Some(bl);
                reindented[al] = true;
            }
        }
        Some(Delta {
            changed,
            kept,
            hunks,
            after_to_before,
            reindented,
        })
    }

    /// The before line an after line was kept from (re-indented
    /// included); None = added (or past the end).
    pub fn before_of(&self, after: usize) -> Option<usize> {
        self.after_to_before.get(after).copied().flatten()
    }

    /// The after line was kept.
    pub fn is_kept(&self, after: usize) -> bool {
        self.before_of(after).is_some()
    }

    /// The after line was kept only as a re-indented line.
    pub fn is_reindented(&self, after: usize) -> bool {
        self.reindented.get(after).copied().unwrap_or(false)
    }

    /// The after line was added (a line past the end is neither).
    pub fn is_added(&self, after: usize) -> bool {
        after < self.after_to_before.len() && !self.is_kept(after)
    }
}

impl Hunks {
    fn new(kept: &[(usize, usize)], before: &[&str], after_lines: usize) -> Hunks {
        let fences: Vec<(usize, usize)> = kept
            .iter()
            .copied()
            .filter(|&(b, _)| !before[b - 1].trim().is_empty())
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
            before: count(before.len(), |f| f.0),
            after: count(after_lines, |f| f.1),
        }
    }
}
