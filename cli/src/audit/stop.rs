//! What the Stop hook prints (plan v2.36 step 7): one output object at
//! most per Stop, over every audited project's spoken lines — nothing
//! when no project says anything; `{"decision":"block","reason":…}` when
//! one blocks (every project's lines, the summary among them, ride the
//! reason); else `{"systemMessage":…}`, the field Claude Code shows the
//! user and does not hand the model, exit 0. Never two objects. Also the
//! summary's two feed counts: the writes this session's PreToolUse leg
//! probed, and refused, since its previous Stop.

use serde_json::{Value, json};
use std::path::Path;

/// One audited project's lines, joined, and whether its verdict blocks.
pub(super) struct Spoken {
    pub text: String,
    pub block: bool,
}

/// The Stop's one output object, or None: silence. Both shapes ride the
/// Stop's 400-token budget (§4.4 B4, hookio::clip).
pub(super) fn payload(spoken: &[Spoken]) -> Option<Value> {
    let texts: Vec<&str> = (spoken.iter().map(|s| s.text.as_str()))
        .filter(|t| !t.is_empty())
        .collect();
    let block = spoken.iter().any(|s| s.block);
    if texts.is_empty() && !block {
        return None;
    }
    let text = crate::hookio::clip(&texts.join(" "), crate::hookio::STOP_BUDGET_TOKENS);
    Some(match block {
        true => json!({"decision": "block", "reason": text}),
        false => json!({"systemMessage": text}),
    })
}

/// [writes probed, writes refused] since this session's previous Stop
/// line (`stop_audit`, skipped or not) — since the session's first line
/// when it has none. Read before this Stop writes its own line; a feed
/// that does not read counts nothing (hookio::session_lines). Every
/// decided PreToolUse event writes exactly one `probe` line
/// (guard.rs:130 `let line = probe::line`), whose `decision` is the
/// whole event's tier (guard.rs:126 `let decided = emit_reasons`): the
/// duplicate probe, the hard budget, the graded zone, the tombstone class and every
/// cancel kind all fold into it, while their own lines (`budget`,
/// `zone`, `tombstone`, `cancel`) ride beside it. So a refused write is
/// one probe line with `decision` = `deny`, whichever class refused it;
/// an `ask` is left to the person and is not counted as refused.
pub(super) fn counts(root: &Path, session: &str) -> [usize; 2] {
    let lines = crate::hookio::session_lines(root, session);
    let since = lines
        .iter()
        .rposition(|v| v["event"] == "stop_audit")
        .map_or(0, |i| i + 1);
    let probes = || lines[since..].iter().filter(|v| v["event"] == "probe");
    [
        probes().count(),
        probes().filter(|v| v["decision"] == "deny").count(),
    ]
}

/// Every Stop that produces NO measurement, said in the feed instead
/// of passing silently: a Stop that writes nothing reads to the M4
/// ledger exactly like a clean one, and that ledger — counted per
/// SESSION (D2-2) — is the stated gate for promoting this audit to
/// deny. `skipped` names which kind: Some(why) = an early return, the
/// audit never ran; None = git resolved the base but not the diff, a
/// real degradation (A9f). Every root here came through the throat
/// (hookio::gated_envelope), which anchors — an anchorless cwd never
/// reaches this function since batch-8 moved the gate there.
pub(super) fn unmeasured(root: &Path, session: &str, skipped: Option<&str>) {
    let mode = crate::config::tier_of(&crate::config::Config::load(root), "observe");
    super::observe::observe_log(
        root,
        super::observe::AuditEvent {
            event: "stop_audit",
            mode: &mode,
            session: Some(session),
            net_loc: 0,
            changed: 0,
            // measuring nothing != failing to measure: only the latter
            dups: skipped.map(|_| 0),
            skipped,
            ..super::observe::AuditEvent::default()
        },
    );
}

#[cfg(test)]
#[path = "../../tests/unit/audit/stop.rs"]
mod tests;
