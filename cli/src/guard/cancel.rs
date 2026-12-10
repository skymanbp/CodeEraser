//! The PreToolUse leg of the cancel class (plan v2.36 steps 5 and 6):
//! this edit's (on-disk, applied) pair measured for code it left
//! disabled — kinds 0 `commented` through 4 `shell` (cli/src/cancel),
//! ways (u) and (d) reading the flow leg's own judgment of the two sides
//! (guard/flow.rs `sides`) — judged over the daemon's core link
//! (cancel/1) and recorded. Each kind judges at its own tier (plan v2.36
//! step 7: `[cancel.kinds]`, else `[cancel] tier`, else the core's
//! factory value); a kind that is off is not measured, and with every
//! kind off the leg returns before it reads the file or parses
//! anything. A `cancel` line lands when the edit has a candidate,
//! carrying the hook's decision as `applied`; over a whole measurement
//! the class speaks one sentence per kind with sites — at `deny` for a
//! deny kind when the core says the deny kinds' sites exceed the budget
//! (`overDeny`), else at `warn` for a kind at warn or deny when the
//! warn group's do (`overWarn`); an observe kind never speaks. No core =
//! a degraded line, never a decision.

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
    let armed = leg::armed(cfg)?;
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
    let f = leg::measure(&[pair], vec![found], armed.on());
    if f.measured.rows.is_empty() {
        return None;
    }
    let judged = judge(root, &f, &armed);
    let mut line = f.feed_json(&judged);
    line["event"] = serde_json::json!("cancel");
    line["file"] = serde_json::json!(env.tool_input.file_path);
    line["mode"] = serde_json::json!(armed.mode());
    line["tiers"] = armed.tiers_json();
    let speak = speech(&f, &judged, &armed, fence);
    Some(Pending { line, speak })
}

/// What the class says over a whole measurement whose tier group the
/// core found over, and the lines its kind 1 and 2 sites stand on when
/// it says anything.
fn speech(
    f: &Findings,
    judged: &Result<Judged, String>,
    armed: &leg::Armed,
    fence: Fence,
) -> Speech {
    let Ok(j) = judged else {
        return Speech::default();
    };
    if f.measured.degraded > 0 || !(j.over_warn || j.over_deny) {
        return Speech::default();
    }
    let said = spoken(f, j, armed, fence);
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

/// One sentence per kind with sites, at the tier its group speaks at
/// (spoken_tier).
fn spoken(f: &Findings, j: &Judged, armed: &leg::Armed, fence: Fence) -> Vec<(&'static str, Said)> {
    j.by_kind()
        .into_iter()
        .filter(|&(_, sites)| sites > 0)
        .filter_map(|(kind, sites)| {
            let tier = spoken_tier(armed.tier(kind)?, j)?;
            let shown = f.places(j).filter(|p| p.kind == kind).take(3).collect();
            let said = Said::Cancel {
                kind,
                sites,
                budget: armed.budget,
                fence,
                shown,
            };
            Some((tier, said))
        })
        .collect()
}

/// A kind's spoken tier (CE.Cancel's tier groups): a deny kind at
/// `deny` when the deny kinds' sites exceed the budget; a warn or deny
/// kind at `warn` when the warn group's do; else silent. A warn kind's
/// sites never count toward a block.
fn spoken_tier(tier: &'static str, j: &Judged) -> Option<&'static str> {
    match tier {
        "deny" if j.over_deny => Some("deny"),
        "deny" | "warn" if j.over_warn => Some("warn"),
        _ => None,
    }
}

/// The feed line, once the hook has decided at `decided`
/// (guard.rs `applied_of`).
pub(super) fn record(root: &Path, env: &Envelope, pending: Option<Pending>, decided: &str) {
    if let Some(mut p) = pending {
        p.line["applied"] = super::applied_of(decided);
        super::feed(root, env, p.line);
    }
}

/// The judgment over the daemon-owned core link: only the rows, the
/// budget and the tier knobs cross the socket, and every failure is
/// named.
fn judge(root: &Path, f: &Findings, armed: &leg::Armed) -> Result<Judged, String> {
    let rows = wire::rows(&f.measured);
    let wide: Vec<Vec<u64>> = rows.iter().map(|r| r.to_vec()).collect();
    let req = Request::Cancel {
        rows: wide,
        budget: Some(armed.budget),
        tiers: armed.knobs(),
    };
    let reply = client::relay(root, &req)?;
    wire::consume(&reply, &rows)
}

#[cfg(test)]
#[path = "../../tests/unit/guard/cancel.rs"]
mod tests;
