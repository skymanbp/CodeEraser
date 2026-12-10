//! The PreToolUse leg of the flow class (plan v2.31 step 5; design
//! booklet docs/reference/analysis-track.md §5.4): this write's
//! (on-disk, applied) pair, each side lowered (flow::lower) and judged
//! over the daemon's core link (flow/1), the findings placed through
//! each side's legend, and the after side's findings the before side
//! does not account for (`novel` below) counted as NOVEL — the guard's
//! own semantics: a finding the file already carried is not this
//! write's doing. Only a judged language's non-advisory findings make
//! the condition; the class speaks at its OWN tier (`[flow] tier`,
//! default observe) and never on a degraded side. A `flow` line lands
//! when the after side has a finding or a side could not be judged
//! (no core, a daemon without the family: named, never a decision).
//! Each side is judged once (`sides`); the cancel leg reads the same
//! judgment (guard/cancel.rs, plan v2.36 step 6).

use super::envelope::Envelope;
use super::speech::Said;
use crate::config::{Config, SILENT_TIER};
use crate::daemon::client;
use crate::daemon::proto::{FlowTables, Request};
use crate::flow::lower::{Lowered, lower_file};
use crate::flow::wire;
use crate::flow_report::{self as fr, Placed};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// What the leg leaves for the hook: the feed line, the class's reason
/// at its own tier when the condition holds, and the novel findings it
/// was built from (`spoken`).
pub(super) struct Pending {
    pub line: Value,
    pub speak: Option<(&'static str, Said)>,
    novel: Vec<Placed>,
}

impl Pending {
    /// The reason as said beside the cancel class (plan v2.36 step 6):
    /// a novel finding on a line where the cancel class speaks for a
    /// kind 1 or 2 site is that class's to say, so the sentence keeps
    /// the other findings and is not said when none is left. The feed
    /// line keeps every finding.
    pub(super) fn spoken(&mut self, cancelled: &[usize]) -> Option<(&'static str, Said)> {
        let (tier, said) = self.speak.take()?;
        let Said::FlowNovel { file, .. } = &said else {
            return Some((tier, said));
        };
        if cancelled.is_empty() {
            return Some((tier, said));
        }
        let at = |p: &&Placed| !cancelled.contains(&(p.line as usize));
        let kept: Vec<&Placed> = self.novel.iter().filter(at).collect();
        sentence(file, &kept).map(|s| (tier, s))
    }
}

/// The class's reason over novel findings: the first one named and the
/// count, when the core judged at least one of them.
fn sentence(file: &str, novel: &[&Placed]) -> Option<Said> {
    let first = novel.first().filter(|_| novel.iter().any(|p| p.judged))?;
    Some(Said::FlowNovel {
        file: file.to_owned(),
        novel: novel.len(),
        unit: first.unit.clone(),
        kind: first.kind,
        line: first.line,
    })
}

/// One Write/Edit's two sides, each judged once over the daemon: the
/// after side's lowering and the placed findings of both, or the first
/// side's named reason there are none.
pub(super) struct Sides {
    pub after: Lowered,
    pub found: Result<(Vec<Placed>, Vec<Placed>), String>,
}

/// Lower and judge one Write/Edit: a judged language with a flow table,
/// inside the config's walk, whose applied text parses into at least
/// one unit. A new file's before side is empty.
pub(super) fn sides(
    root: &Path,
    env: &Envelope,
    cfg: Option<&Config>,
    applied: &str,
) -> Option<Sides> {
    let (lang, before_text) = env.judged_pair(root, cfg)?;
    let after = lower_file(applied, lang)?;
    if after.units.is_empty() {
        return None;
    }
    let before = lower_file(&before_text, lang)?;
    let found = match (placed(root, &before), placed(root, &after)) {
        (Ok(b), Ok(a)) => Ok((b, a)),
        (Err(why), _) | (_, Err(why)) => Err(why),
    };
    Some(Sides { after, found })
}

/// The flow class over the write's judged sides.
pub(super) fn observe(env: &Envelope, cfg: Option<&Config>, s: &Sides) -> Option<Pending> {
    let (flow, novel) = match &s.found {
        Ok((_, a)) if a.is_empty() => return None,
        Ok((b, a)) => measured(b, a, &s.after),
        Err(why) => (degraded(&s.after, why), Vec::new()),
    };
    let tier = tier(cfg);
    let file = &env.tool_input.file_path;
    // the condition: a novel finding the core judged (its bit, 9.0.0:
    // a judged language and a kind that is not advisory), at a tier
    // that speaks
    let refs: Vec<&Placed> = novel.iter().collect();
    let speak = (tier != SILENT_TIER)
        .then(|| sentence(file, &refs))
        .flatten()
        .map(|s| (tier, s));
    let line = json!({ "event": "flow", "file": file, "mode": tier, "flow": flow });
    Some(Pending { line, speak, novel })
}

/// The feed object over two judged sides, and the write's novel
/// non-advisory findings (the condition, when the language is judged).
fn measured(b: &[Placed], a: &[Placed], after: &Lowered) -> (Value, Vec<Placed>) {
    let novel: Vec<Placed> = novel(b, a)
        .into_iter()
        .filter(|p| !fr::advisory(p.kind))
        .cloned()
        .collect();
    let obj = json!({
        "units": after.units.len(),
        "before": b.len(),
        "after": a.len(),
        "novel": novel.len(),
        "kinds": fr::kinds_json(a.iter().map(|p| p.kind)),
        "judged": fr::lang_judged(after.lang),
    });
    (obj, novel)
}

fn degraded(after: &Lowered, why: &str) -> Value {
    json!({
        "units": after.units.len(),
        "judged": fr::lang_judged(after.lang),
        "degraded": why,
    })
}

/// One side's findings, placed: each request batch of its units asked
/// over the daemon (the tables flow::wire::body assembled, forwarded
/// as they are), the reply consumed against what was sent. A side with
/// no unit asks nothing; a degraded reply is its named reason.
fn placed(root: &Path, file: &Lowered) -> Result<Vec<Placed>, String> {
    let files = std::slice::from_ref(file);
    let mut out = Vec::new();
    for sent in wire::plan(files).0 {
        let tables: FlowTables =
            serde_json::from_value(wire::body(&sent)).map_err(|e| e.to_string())?;
        let reply = client::relay(root, &Request::Flow(tables))?;
        crate::corelink::judged::degraded(&reply)?;
        let judged = wire::consume(&reply, &sent)?;
        let nth = |f: &wire::Finding| sent.units[f.u].0.nth;
        out.extend(
            judged
                .findings
                .iter()
                .filter_map(|f| fr::place(file, nth(f), f)),
        );
    }
    Ok(out)
}

/// The class's tier as declared or its route default (valid by load);
/// the silent tier when the config did not read.
fn tier(cfg: Option<&Config>) -> &'static str {
    crate::config::static_tier(cfg.map_or(SILENT_TIER, |c| c.flow.tier()), SILENT_TIER)
}

/// A finding's identity across the two sides of one write: `(unit
/// name, kind, variable name)` — the guard's own novel semantics (the
/// duplicate probe's, K step 11; design booklet §5.4). A line number
/// never enters the key: a finding that moved because lines were added
/// above it is the same finding. A renamed unit or variable is a new
/// key, and so a new finding.
type Key = (String, u8, String);

fn key(p: &Placed) -> Key {
    (p.unit.clone(), p.kind, p.var.clone().unwrap_or_default())
}

/// What a write brings: the after findings the before side does not
/// account for, in the after side's order — a multiset difference,
/// each before finding cancelling one after finding with its key.
fn novel<'a>(before: &[Placed], after: &'a [Placed]) -> Vec<&'a Placed> {
    let mut left: BTreeMap<Key, usize> = BTreeMap::new();
    for p in before {
        *left.entry(key(p)).or_default() += 1;
    }
    after
        .iter()
        .filter(|p| match left.get_mut(&key(p)) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

#[cfg(test)]
#[path = "../../tests/unit/guard/flow_novel.rs"]
mod tests;
