//! The flow class's leg of the Stop audit and the git-hook faces (plan
//! v2.31 step 5; design booklet §5.4): every changed file's after side
//! the tombstone leg already read (one git batch for every text leg),
//! lowered and judged once over the audit's core link (flow/1), the
//! feed's `flow` object counting what the core found — files, units,
//! findings, the findings by kind, the judged ones. Counts only: the
//! sites are `ce flow`'s. Never a block at any tier — the Stop is not
//! this class's decision point, and §4.2 promotes nothing without a
//! record. No changed unit = no key; no core = the object names why.
//! The same judgment, placed per file, is handed to the cancel leg
//! (audit/cancel.rs, plan v2.36 step 6): no after side is asked twice.

use crate::corelink::Link;
use crate::flow::lower::{Lowered, lower_file};
use crate::flow::wire::Verdict;
use crate::flow_report::{Placed, kinds_json, place};
use crate::tombstone::texts::Loaded;
use serde_json::{Value, json};

/// Each changed pair's after side as the leg judged it, by the pair's
/// index in the batch: None = no unit after (nothing asked), else the
/// side's placed findings or the named reason there are none.
pub(super) type Afters = Vec<Option<Result<Vec<Placed>, String>>>;

pub(super) fn leg(loaded: &[Loaded], link: Option<&mut Link>) -> (Option<Value>, Afters) {
    let lowered: Vec<Option<Lowered>> = loaded
        .iter()
        .map(|l| lower_file(&l.after, l.lang).filter(|f| !f.units.is_empty()))
        .collect();
    let has: Vec<bool> = lowered.iter().map(Option::is_some).collect();
    let files: Vec<Lowered> = lowered.into_iter().flatten().collect();
    if files.is_empty() {
        return (None, vec![None; loaded.len()]);
    }
    let units: usize = files.iter().map(|f| f.units.len()).sum();
    let mut v = json!({ "files": files.len(), "units": units });
    let verdict = match link {
        Some(l) => crate::flow::wire::judge(l, &files),
        None => Err("core unavailable".into()),
    };
    let mut placed = per_file(&files, &verdict).into_iter();
    let afters = has
        .iter()
        .map(|&h| if h { placed.next() } else { None })
        .collect();
    match verdict {
        Ok(verdict) => {
            let found = || verdict.findings.iter().map(|(_, _, x)| x);
            v["findings"] = json!(verdict.findings.len());
            v["kinds"] = kinds_json(found().map(|x| x.kind));
            // the core's bit per finding (9.0.0), never this side's rule
            v["judged"] = json!(found().filter(|x| x.judged).count());
        }
        Err(why) => v["degraded"] = json!(why),
    }
    (Some(v), afters)
}

/// A verdict over `files` placed per file, or its named reason for
/// each file.
pub(super) fn per_file(
    files: &[Lowered],
    verdict: &Result<Verdict, String>,
) -> Vec<Result<Vec<Placed>, String>> {
    let of_file = |k: usize, v: &Verdict| {
        let found = v.findings.iter().filter(|(f, _, _)| *f == k);
        found
            .filter_map(|(_, nth, x)| place(&files[k], *nth, x))
            .collect()
    };
    (0..files.len())
        .map(|k| {
            verdict
                .as_ref()
                .map(|v| of_file(k, v))
                .map_err(String::clone)
        })
        .collect()
}
