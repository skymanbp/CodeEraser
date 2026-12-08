//! The PreToolUse leg of the cancel class (plan v2.36 step 5): this
//! edit's (on-disk, applied) pair measured for code it left disabled —
//! kind 0 `commented`, kind 4 `shell` (cli/src/cancel) — judged over the
//! daemon's core link (cancel/1) and recorded. The class is OFF unless
//! `[cancel] tier` is declared: then the leg returns before it reads the
//! file or parses anything. Declared, a `cancel` line lands when the
//! edit has a candidate, carrying the hook's decision as `applied`; the
//! class speaks at its tier, one sentence per kind with sites, only when
//! a budget is declared, the core says it is exceeded and the
//! measurement was whole. No core = a degraded line, never a decision.

use super::envelope::Envelope;
use super::speech::{Fence, Said};
use crate::cancel::leg::{self, Findings, Pair};
use crate::cancel::wire::{self, Judged};
use crate::cancel::{KIND_COMMENTED, KIND_SHELL};
use crate::config::Config;
use crate::daemon::client;
use crate::daemon::proto::Request;
use std::path::Path;

/// Measure and judge one Write/Edit; None when the class is off or the
/// edit has no candidate. Scope is the budget rule's (a judged
/// language, inside the config's walk), the text the hook's one
/// applied text.
pub(super) fn observe(
    root: &Path,
    env: &Envelope,
    cfg: Option<&Config>,
    fence: Fence,
    applied: &str,
) -> Option<Pending> {
    let (tier, budget) = leg::armed(cfg)?;
    let (lang, before) = env.judged_pair(root, cfg)?;
    let rel = crate::scan::walk::rel_str(root, Path::new(&env.tool_input.file_path));
    let pair = Pair {
        rel: &rel,
        lang,
        before: &before,
        after: applied,
    };
    let f = leg::measure(&[pair]);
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
            spoken(&f, j, tier, budget, fence)
        }
        _ => Vec::new(),
    };
    Some(Pending { line, speak })
}

/// What the leg leaves for the hook (guard.rs `Pending`): the class's
/// sentences at its tier, one per kind with sites.
pub(super) type Pending = super::Pending<Vec<(&'static str, Said)>>;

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
    [(KIND_COMMENTED, j.commented), (KIND_SHELL, j.shell)]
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
