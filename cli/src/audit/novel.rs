//! The audit's novelty count (plan v2.36 step 7): of the clone blocks the
//! audit convicted, how many did the change bring? The write probe's
//! novelty in the audit's terms — a convicted block is novel iff its
//! token run occurs more often in the changed part of the tree as it is
//! now than in the same files at HEAD (the base the audit's changed set
//! is read from; what the audit sees of a session is its difference
//! from HEAD). Unchanged files count alike on both sides, so the two
//! sums are the tree-wide counts.
//!
//! Rust measures: the changed part of the tree is read once by the
//! relocation stage's reader (dedup::relocate::tree — the working tree
//! on every event, the tree the blocks were convicted on, so a precommit
//! or commitmsg counts the working side too), each block's run is read
//! back off its token offsets with its lines checked, and the two counts
//! ride a second audit.request over the convicted rows with the parallel
//! `counts` table. The core judges (CE.Audit.Cost.novelRow). Asked only
//! when something convicted; every failure is a named reason in place
//! of the count, the conviction standing as it was.

use crate::corelink::{Link, judged};
use crate::dedup::pairs::Block;
use crate::dedup::relocate::tree::Tree;
use crate::dedup::tokens::{self, Token};
use crate::scan::lang::Lang;
use serde_json::{Value, json};
use std::path::Path;

/// Token comparisons one count may cost: every convicted block's run is
/// looked for once in every stream of the tree, so the work is the
/// blocks times the tokens on both sides. Past it nothing is scanned —
/// the count is unread, named `cap_work`, the conviction standing.
pub const NOVEL_WORK: u64 = 1 << 30;

/// Why the novel count is missing: the summary says which (`DupState`),
/// the feed writes the words (`novel_unread`, `words`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unmeasured {
    /// The count passed its work bound (audit/novel.rs `NOVEL_WORK`).
    Work(u64),
    /// Any other reason, by name.
    Unread(String),
}

impl Unmeasured {
    /// The reason in the feed's words: the bound with its work, or the
    /// reason's own text.
    pub fn words(&self) -> String {
        match self {
            Unmeasured::Work(work) => format!("cap_work: {work}"),
            Unmeasured::Unread(why) => why.clone(),
        }
    }
}

/// The count, and the work it was going to cost (0 when the tree could
/// not be read): a measurement reading, never written to the feed.
pub(super) struct Counted {
    pub novel: Result<usize, Unmeasured>,
    pub work: u64,
}

/// The novel blocks among `blocks` (the convicted ones, with their
/// touch bits `bits`), or why they could not be counted.
pub(super) fn count(
    root: &Path,
    (blocks, bits): (&[&Block], &[[i64; 2]]),
    excludes: &[String],
    link: &mut Link,
) -> Counted {
    let tree = match Tree::read(root, None, excludes) {
        Ok(tree) => tree,
        Err(why) => {
            return Counted {
                novel: Err(Unmeasured::Unread(why)),
                work: 0,
            };
        }
    };
    let work = (blocks.len() as u64).saturating_mul(tree.tokens());
    let novel = match over_work(work) {
        Some(why) => Err(why),
        None => counted(root, &tree, (blocks, bits), link).map_err(Unmeasured::Unread),
    };
    Counted { novel, work }
}

/// The bound: `work` past NOVEL_WORK names itself.
fn over_work(work: u64) -> Option<Unmeasured> {
    (work > NOVEL_WORK).then_some(Unmeasured::Work(work))
}

/// Each block's two counts, then the core's verdict over them.
fn counted(
    root: &Path,
    tree: &Tree,
    (blocks, bits): (&[&Block], &[[i64; 2]]),
    link: &mut Link,
) -> Result<usize, String> {
    let mut counts = Vec::with_capacity(blocks.len());
    for b in blocks {
        let run = run(root, tree, b)?;
        counts.push([tree.head(&run), tree.now(&run)]);
    }
    let reply = link
        .request("audit", json!({ "rows": bits, "counts": counts }))
        .map_err(|e| format!("core: {e}"))?;
    novel(&reply, blocks.len())
}

/// The reply read strictly: every row it was sent convicts (each one
/// did a moment ago), `novel` ascends within them; a degraded reply is
/// a named non-count.
fn novel(reply: &Value, sent: usize) -> Result<usize, String> {
    let core = |e: judged::Unread| format!("core: {e}");
    judged::degraded(reply).map_err(core)?;
    let dups: Vec<usize> = judged::table(reply, "dups").map_err(core)?;
    if dups != (0..sent).collect::<Vec<_>>() {
        return Err("core: wire skew: the convicted rows did not all convict".into());
    }
    let novel = crate::dedup::relocate::ascending_within(reply, "novel", sent)
        .map_err(|e| format!("core: {e}"))?;
    Ok(novel.len())
}

/// The block's run as token hashes, read off a side the tree holds on
/// its working side, else off side a's file as it stands (both sides
/// unchanged against HEAD: a staged file the working tree put back).
/// The window's first and last lines must be the block's own; a window
/// that is not names the file — the tree moved under the audit.
fn run(root: &Path, tree: &Tree, b: &Block) -> Result<Vec<u64>, String> {
    let sides = [
        (&b.a_file, b.a_tok, b.a_start, b.a_end),
        (&b.b_file, b.b_tok, b.b_start, b.b_end),
    ];
    for (file, at, start, end) in sides {
        if tree.has(file) {
            let window = tree.window(file, at, b.tokens);
            return checked(window, start, end).ok_or_else(|| format!("stale run: {file}"));
        }
    }
    let (file, at, start, end) = sides[0];
    let lang = Lang::from_path(Path::new(file))
        .filter(|l| l.fingerprints())
        .ok_or_else(|| format!("language: {file}"))?;
    let text = crate::tombstone::texts::read_capped(&root.join(file))
        .ok_or_else(|| format!("unread: {file}"))?;
    let stream = tokens::stream(text.as_bytes(), lang).map_err(|e| format!("tokenise: {e}"))?;
    let window = stream.get(at..at.saturating_add(b.tokens));
    checked(window, start, end).ok_or_else(|| format!("stale run: {file}"))
}

/// A window's hashes when its first token starts on `start` and its last
/// ends on `end`.
fn checked(window: Option<&[Token]>, start: usize, end: usize) -> Option<Vec<u64>> {
    let w = window.filter(|w| !w.is_empty())?;
    (w[0].start_line == start && w[w.len() - 1].end_line == end)
        .then(|| w.iter().map(|t| t.hash).collect())
}

#[cfg(test)]
#[path = "../../tests/unit/audit/novel.rs"]
mod tests;
