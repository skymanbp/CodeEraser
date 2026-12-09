//! The PreToolUse leg of the cancel class (plan v2.36 steps 5 and 6):
//! this edit's (on-disk, applied) pair measured for code it left
//! disabled — kinds 0 `commented` through 4 `shell` (cli/src/cancel),
//! ways (u) and (d) reading the flow leg's own judgment of the two sides
//! (guard/flow.rs `sides`) — judged over the daemon's core link
//! (cancel/1) and recorded. The class is OFF unless
//! `[cancel] tier` is declared: then the leg returns before it reads the
//! file or parses anything. Declared, a `cancel` line lands when the
//! edit has a candidate, carrying the hook's decision as `applied`; the
//! class speaks at its tier, one sentence per kind with sites, only when
//! a budget is declared, the core says it is exceeded and the
//! measurement was whole. No core = a degraded line, never a decision.

use super::envelope::Envelope;
use super::flow::Sides;
use super::speech::{Fence, Said};
use crate::cancel::flowed;
use crate::cancel::leg::{self, Findings, Pair};
use crate::cancel::wire::{self, Judged};
use crate::config::Config;
use crate::daemon::client;
use crate::daemon::proto::Request;
use std::path::Path;

/// Measure and judge one Write/Edit; None when the class is off or the
/// edit has no candidate. Scope is the budget rule's (a judged
/// language, inside the config's walk), the text the hook's one
/// applied text, the flow judgment the flow leg's (None: it asked none).
pub(super) fn observe(
    root: &Path,
    env: &Envelope,
    cfg: Option<&(Config, Fence)>,
    applied: &str,
    flow: Option<&Sides>,
) -> Option<Pending> {
    let (cfg, fence) = cfg.map_or((None, Fence::None), |(c, f)| (Some(c), *f));
    let (tier, budget) = leg::armed(cfg)?;
    let (lang, before) = env.judged_pair(root, cfg)?;
    let rel = crate::scan::walk::rel_str(root, Path::new(&env.tool_input.file_path));
    let pair = Pair {
        rel: &rel,
        lang,
        before: &before,
        after: applied,
    };
    let found = flow.map(|s| {
        let pair = |(before, after): &(_, _)| flowed::Findings {
            before: Vec::clone(before),
            after: Vec::clone(after),
        };
        s.found.as_ref().map(pair).map_err(String::clone)
    });
    let f = leg::measure(&[pair], vec![found]);
    if f.measured.rows.is_empty() {
        return None;
    }
    let judged = judge(root, &f, budget);
    let mut line = f.feed_json(&judged);
    line["event"] = serde_json::json!("cancel");
    line["file"] = serde_json::json!(env.tool_input.file_path);
    line["mode"] = serde_json::json!(tier);
    let speak = match &judged {
        Ok(j) if tier != "observe" && f.measured.degraded == 0 && j.over => {
            let said = spoken(&f, j, tier, budget, fence);
            let flowed = [
                crate::cancel::switched::KIND,
                crate::cancel::overridden::KIND,
            ];
            let lines = f
                .places(j)
                .filter(|p| !said.is_empty() && flowed.contains(&p.kind));
            Speech {
                lines: lines.map(|p| p.line).collect(),
                said,
            }
        }
        _ => Speech::default(),
    };
    Some(Pending { line, speak })
}

/// What the leg leaves for the hook (guard.rs `Pending`): the class's
/// sentences at its tier, one per kind with sites, and the lines its
/// kind 1 and 2 sites stand on when it speaks (the flow sentence leaves
/// those lines to it, guard/flow.rs `Pending::spoken`).
pub(super) type Pending = super::Pending<Speech>;

#[derive(Default)]
pub(super) struct Speech {
    pub said: Vec<(&'static str, Said)>,
    pub lines: Vec<usize>,
}

/// One sentence per kind with sites, at the class's tier (`over` is
/// only ever true under a declared budget, knob 0).
fn spoken(
    f: &Findings,
    j: &Judged,
    tier: &'static str,
    budget: Option<u32>,
    fence: Fence,
) -> Vec<(&'static str, Said)> {
    let Some(budget) = budget else {
        return Vec::new();
    };
    j.by_kind()
        .into_iter()
        .filter(|&(_, sites)| sites > 0)
        .map(|(kind, sites)| {
            let shown = f.places(j).filter(|p| p.kind == kind).take(3).collect();
            let said = Said::Cancel {
                kind,
                sites,
                budget,
                fence,
                shown,
            };
            (tier, said)
        })
        .collect()
}

/// The feed line, once the hook has decided at `decided`
/// (guard.rs `applied_of`).
pub(super) fn record(root: &Path, env: &Envelope, pending: Option<Pending>, decided: &str) {
    if let Some(mut p) = pending {
        p.line["applied"] = super::applied_of(decided);
        super::feed(root, env, p.line);
    }
}

/// The judgment over the daemon-owned core link: only the rows and the
/// budget cross the socket, and every failure is named.
fn judge(root: &Path, f: &Findings, budget: Option<u32>) -> Result<Judged, String> {
    let rows = wire::rows(&f.measured);
    let wide: Vec<Vec<u64>> = rows.iter().map(|r| r.to_vec()).collect();
    let reply = client::relay(root, &Request::Cancel { rows: wide, budget })?;
    wire::consume(&reply, &rows)
}

#[cfg(test)]
#[path = "../../tests/unit/guard/cancel.rs"]
mod tests;
