//! Relocation credit for the duplicate-write class (v2.35 guard lane,
//! GD4) — the measuring half. Asked only on the would-refuse path (the
//! probe left novel matches): for each match, the occurrences of its
//! matched token run in HEAD and in the tree the write leaves, over
//! C = every path `diff HEAD` names (A / M / D / T — staged additions
//! included), U = untracked files, and the target T as applied, in
//! every fingerprinting language (the probe's candidates are not
//! language-filtered). Unchanged files count alike on both sides, so
//! the sums are the tree-wide counts; the verdict is the core's
//! (relocate/1, CE.Relocate). The changed part of the tree is read by
//! the reader the audit's novelty count shares (dedup::relocate::tree),
//! every answer bounded: no git, no HEAD, a cap, an unread blob,
//! an Edit that does not apply or a core that does not answer is no
//! credit — the refusal as it stood, the reason in the feed
//! (`relocation`). An allowance never rides an unanswered question.

use super::applied::Applied;
use super::envelope::Envelope;
use crate::daemon::{client, proto::Request};
use crate::dedup::relocate::{
    self,
    tree::{Tree, hashes},
};
use crate::scan::lang::Lang;
use std::path::Path;

/// What the stage concluded: which matches are relocations (indices
/// into the matches it was handed), whether every one is (then the
/// class does not refuse), or why it could not answer.
pub(super) struct Credit {
    pub moved: Vec<usize>,
    pub all: bool,
    pub why_not: Option<String>,
}

impl Credit {
    fn none(why: impl Into<String>) -> Self {
        Credit {
            moved: Vec::new(),
            all: false,
            why_not: Some(why.into()),
        }
    }
}

/// The stage over one would-refuse write.
pub(super) fn credit(
    root: &Path,
    env: &Envelope,
    probed: &str,
    applied: Option<&Applied>,
    matches: &[serde_json::Value],
) -> Credit {
    match counted(root, env, probed, applied, matches) {
        Err(why) => Credit::none(why),
        Ok(rows) => match judged(root, &rows) {
            Ok(v) => Credit {
                moved: v.moved,
                all: v.all,
                why_not: None,
            },
            Err(why) => Credit::none(format!("core: {why}")),
        },
    }
}

/// The core's verdict over the daemon's held link.
fn judged(root: &Path, rows: &[[u64; 2]]) -> Result<relocate::Verdict, String> {
    let reply = client::relay(
        root,
        &Request::Relocate {
            rows: rows.to_vec(),
        },
    )?;
    relocate::consume(&reply, rows.len())
}

/// One `[occHead, occNow]` row per match, or why there are none.
fn counted(
    root: &Path,
    env: &Envelope,
    probed: &str,
    applied: Option<&Applied>,
    matches: &[serde_json::Value],
) -> Result<Vec<[u64; 2]>, String> {
    let target = Path::new(&env.tool_input.file_path);
    let lang = Lang::from_path(target)
        .filter(|l| l.fingerprints())
        .ok_or("language")?;
    let applied = applied.ok_or("unapplied")?;
    let runs = runs(probed, lang, matches)?;
    let rel = crate::scan::walk::rel_str(root, target);
    let tree = Tree::read(root, Some(&rel), &[])?;
    let mut rows: Vec<[u64; 2]> = runs.iter().map(|r| [tree.head(r), tree.now(r)]).collect();
    let own = hashes(applied.text.as_bytes(), lang)?;
    for (row, run) in rows.iter_mut().zip(&runs) {
        row[1] += relocate::tree::occurrences(&own, run);
    }
    Ok(rows)
}

/// Each match's run off the probed content's own token stream: the
/// daemon names where in the content it matched (`at`) and how long.
fn runs(probed: &str, lang: Lang, matches: &[serde_json::Value]) -> Result<Vec<Vec<u64>>, String> {
    let stream = hashes(probed.as_bytes(), lang)?;
    matches
        .iter()
        .map(|m| {
            let at = m["at"].as_u64().ok_or("no snippet offset")? as usize;
            let len = m["tokens"].as_u64().ok_or("no run length")? as usize;
            stream
                .get(at..at + len)
                .map(<[u64]>::to_vec)
                .ok_or_else(|| "snippet offset past the content".to_string())
        })
        .collect()
}
