//! The changed part of the tree as token streams — the one reader the
//! relocation stage (guard/relocate.rs) and the audit's novelty count
//! (audit/novel.rs) share: HEAD's side and the working side of every
//! file that differs from HEAD (C = every path `diff HEAD` names, A / M /
//! D / T, staged additions included; U = untracked files), in every
//! fingerprinting language, in scope. Unchanged files count alike on
//! both sides, so a run's two sums over this part are the tree-wide
//! counts. Lifted from guard/relocate.rs (plan v2.36 step 7): two git
//! reads spawned together, one `cat-file --batch` for the HEAD blobs
//! (the audit reader's own, and its caps), every answer bounded — no
//! git, no HEAD, a cap or an unread blob is an error naming why.
//!
//! The guard names its write's target: the target's HEAD side is read
//! (when HEAD has it) and its working side never is, the write's own
//! text being counted from its applied form. The audit names none.

use crate::dedup::tokens::{self, Token};
use crate::fourclass::session::PathPair;
use crate::scan::lang::Lang;
use crate::tombstone::texts::{self, Side};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The occurrences of `run` (a hash sequence) as a contiguous run in
/// `stream`, every start position counted — overlapping occurrences
/// included, both sides of the comparison counted alike.
pub fn occurrences(stream: &[u64], run: &[u64]) -> u64 {
    if run.is_empty() || run.len() > stream.len() {
        return 0;
    }
    stream.windows(run.len()).filter(|w| *w == run).count() as u64
}

/// Bytes the HEAD and working texts of one measurement may total; past
/// it nothing is counted (the per-blob READ_CAP and the file cap
/// PAIR_CAP are the audit reader's own).
pub const RELOC_BYTES: usize = 16 << 20;

/// The two sides' token streams, and each working-side file's tokens by
/// its ce-root-relative path (a run is read off them by offset).
pub struct Tree {
    head: Vec<Vec<u64>>,
    now: Vec<Vec<u64>>,
    files: BTreeMap<String, Vec<Token>>,
}

impl Tree {
    /// The tree under `root`: `target` is the guard's write (its working
    /// side left out), `excludes` the walk's extra exclusions.
    pub fn read(root: &Path, target: Option<&str>, excludes: &[String]) -> Result<Tree, String> {
        let (changed, untracked) = std::thread::scope(|s| {
            let diff = s.spawn(|| {
                let args = ["diff", "--name-status", "-z", "--no-renames", "HEAD"];
                crate::churn::git(root, &args)
            });
            let others = s.spawn(|| {
                let args = ["ls-files", "--others", "--exclude-standard", "-z"];
                crate::churn::git(root, &args)
            });
            (diff.join(), others.join())
        });
        let changed = changed
            .map_err(|_| "git diff panicked")?
            .map_err(|e| format!("git: {e}"))?;
        let untracked = untracked
            .map_err(|_| "git ls-files panicked")?
            .map_err(|e| format!("git: {e}"))?;
        let pairs = pairs(root, (&changed, &untracked), target, excludes);
        if pairs.len() > texts::PAIR_CAP {
            return Err(format!("cap_files: {} files differ from HEAD", pairs.len()));
        }
        let (loaded, unread) =
            texts::load(root, &pairs, Side::Rev("HEAD"), Side::Worktree).ok_or("git: cat-file")?;
        if unread > 0 {
            return Err(format!("unread: {unread} file(s)"));
        }
        let bytes: usize = loaded.iter().map(|l| l.before.len() + l.after.len()).sum();
        if bytes > RELOC_BYTES {
            return Err(format!("cap_bytes: {bytes}"));
        }
        let mut tree = Tree {
            head: Vec::new(),
            now: Vec::new(),
            files: BTreeMap::new(),
        };
        for l in &loaded {
            tree.head.push(hashes(l.before.as_bytes(), l.lang)?);
            let now = stream(l.after.as_bytes(), l.lang)?;
            tree.now.push(now.iter().map(|t| t.hash).collect());
            if let Some(rel) = &l.pair.1 {
                tree.files.insert(rel.clone(), now);
            }
        }
        Ok(tree)
    }

    /// The occurrences of `run` on HEAD's side.
    pub fn head(&self, run: &[u64]) -> u64 {
        self.head.iter().map(|s| occurrences(s, run)).sum()
    }

    /// The occurrences of `run` on the working side.
    pub fn now(&self, run: &[u64]) -> u64 {
        self.now.iter().map(|s| occurrences(s, run)).sum()
    }

    /// The tokens on both sides — what one run's two counts scan.
    pub fn tokens(&self) -> u64 {
        let side = |s: &[Vec<u64>]| s.iter().map(|v| v.len() as u64).sum::<u64>();
        side(&self.head) + side(&self.now)
    }

    /// Whether `rel` is a file of the working side.
    pub fn has(&self, rel: &str) -> bool {
        self.files.contains_key(rel)
    }

    /// `len` tokens of the working-side file `rel` from token `at`; None
    /// when the file is not on the working side or the window runs past
    /// its stream.
    pub fn window(&self, rel: &str, at: usize, len: usize) -> Option<&[Token]> {
        self.files.get(rel)?.get(at..at.checked_add(len)?)
    }
}

/// One source's token hashes (the dedup tokenizer, the one stream).
pub fn hashes(src: &[u8], lang: Lang) -> Result<Vec<u64>, String> {
    Ok(stream(src, lang)?.iter().map(|t| t.hash).collect())
}

fn stream(src: &[u8], lang: Lang) -> Result<Vec<Token>, String> {
    tokens::stream(src, lang).map_err(|e| format!("tokenise: {e}"))
}

/// `(HEAD side, working side)` per file: C from `diff --name-status -z`
/// (an added path has no HEAD side, a deleted one no working side), U
/// from `ls-files --others` (working side only), and a target with its
/// HEAD side only (when HEAD has it) — in scope, of a fingerprinting
/// language. A declared submodule's files never appear: the diff names
/// its gitlink, and ls-files does not descend into it.
fn pairs(
    root: &Path,
    (changed, untracked): (&str, &str),
    target: Option<&str>,
    excludes: &[String],
) -> Vec<PathPair> {
    let mut scope = crate::scan::walk::Scope::new(root, excludes).ok();
    let mut keep = |rel: &str| {
        Lang::from_path(Path::new(rel)).is_some_and(|l| l.fingerprints())
            && scope.as_mut().is_some_and(|s| s.contains(Path::new(rel)))
    };
    let is_target = |rel: &str| target == Some(rel);
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut toks = changed.split('\0').filter(|t| !t.is_empty());
    while let (Some(status), Some(rel)) = (toks.next(), toks.next()) {
        if !keep(rel) || !seen.insert(rel.to_string()) {
            continue;
        }
        let head = (!status.starts_with('A')).then(|| rel.to_string());
        let now = (!status.starts_with('D') && !is_target(rel)).then(|| rel.to_string());
        out.push((head, now));
    }
    for rel in untracked.split('\0').filter(|t| !t.is_empty()) {
        // a target among them is marked seen (no HEAD side to read)
        // and counted from its applied text
        if keep(rel) && seen.insert(rel.to_string()) && !is_target(rel) {
            out.push((None, Some(rel.to_string())));
        }
    }
    if let Some(t) = target
        && !seen.contains(t)
        && keep(t)
        && root.join(t).is_file()
    {
        // tracked and unchanged: HEAD has it (its working text is the
        // applied one); an untracked or absent target has no HEAD side
        out.push((Some(t.to_string()), None));
    }
    out
}
