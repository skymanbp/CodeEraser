//! PreToolUse cheap gate (M3, ADR-004). Input: the hook envelope on
//! stdin (empirically captured contract, contracts/fixtures/
//! hook-payloads). Output: the permissionDecision JSON proven by the
//! locally installed cc-enforcer hooks on this exact Claude Code
//! build. FAIL-OPEN: any internal failure allows the edit — a guard
//! must never brick editing; degraded runs land in the observe log.
//! Every probed event is appended to <root>/.ce/observe.ndjson in ALL
//! modes — the untainted M4 evaluation feed (plan D2-1). The PostToolUse
//! leg (settle.rs, `ce settle --hook`) closes the one record this hook
//! cannot write: what the person did with an `ask`.

mod applied;
mod budget;
mod cancel;
mod flow;
mod probe;
mod prompt;
mod relocate;
mod settle;
mod speech;
mod tombstone;
pub mod zone;

// the duplicate class's subtraction, read by the standing false-block
// replay too (cli/tests/it/fpr_replay.rs), so the instrument measures
// the product's rule and keeps no copy of it
pub use probe::{Region, subtract};

use crate::config::Config;
use envelope::Envelope;
use speech::{Fence, Said};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod envelope;

/// Entry point for `ce probe --hook`. Never fails outward.
pub fn run_hook() -> ExitCode {
    let Some((env, root)) = write_event("PreToolUse") else {
        return ExitCode::SUCCESS;
    };
    decide(&root, &env)
}

/// The write hooks' one gate, read by the PreToolUse and the
/// PostToolUse leg alike: the (event, cwd, root, anchor) policy is the
/// throat's (hookio::gated_envelope — batch-8: the anchor rule was a
/// class drifting one copy per hook), the tool-name filter is this
/// family's own, and the project that owns the TARGET judges it
/// (root::judging_root): a nested project with a gate of its own, its
/// own config and index; one without is nobody's here, and the hook
/// stays inert. None = not this family's event. The target gets its
/// one reading here (root::target) and every leg reads that one: a
/// path spelled differently from the root (`..`, letter case, a linked
/// ancestor) is the same file to all of them (plan v2.36 step 7).
fn write_event(event: &str) -> Option<(Envelope, PathBuf)> {
    let (mut env, root) =
        crate::hookio::gated_envelope(event, |e: &Envelope| (&e.hook_event_name, &e.cwd))?;
    if !matches!(env.tool_name.as_str(), "Write" | "Edit") {
        return None;
    }
    let raw = Path::new(&env.tool_input.file_path);
    let target = crate::root::target(&root, Path::new(&env.cwd), raw);
    env.tool_input.file_path = target.to_string_lossy().into_owned();
    let root = crate::root::judging_root(&root, &target)?;
    Some((env, root))
}

/// Entry point for `ce settle --hook`, the PostToolUse leg: the record
/// that a write this hook left to the person at `ask` went through
/// (settle.rs). Never fails outward, never speaks.
pub fn run_settle_hook() -> ExitCode {
    settle::run_hook()
}

/// Entry point for `ce prompt --hook`, the UserPromptSubmit leg: the
/// prompt's instruction names recorded as fingerprints (prompt.rs).
/// Never fails outward, never speaks.
pub fn run_prompt_hook() -> ExitCode {
    prompt::run_hook()
}

/// Both PreToolUse rule classes, one decision: T1/T2 duplicate write
/// (daemon probe) and hard-budget breach (local arithmetic). An
/// unreadable ce.toml downgrades everything to observe (fail-open);
/// an absent one resolves to the §4.2 route defaults via tier().
/// Every feed line of the event waits for the decision (0.11.0): the
/// flow line lands first (0.12.0), the probe line carries the tier the
/// hook decided at, the size classes' lines follow it, the tombstone
/// line carries `applied`.
fn decide(root: &Path, env: &Envelope) -> ExitCode {
    let loaded = Config::load(root);
    let broken = loaded.as_ref().err().cloned();
    // ONE renderer for the tier, the same every other surface uses
    // (audit, health). The local map_or_else stamped a bare "observe"
    // into the feed when ce.toml would not parse — byte-identical to
    // a deliberate observe, which is exactly the drift tier_of exists
    // to prevent, on the one surface that collects the FPR record.
    let mode = crate::config::tier_of(&loaded, crate::config::PROMOTED_DEFAULT);
    // the budgets this hook judges with: the declared config, or the
    // shipped ones while it drifts from the fenced baseline (O33)
    let cfg = loaded.ok().map(|c| zone::fenced(root, c));
    let file_path = &env.tool_input.file_path;
    // the write as it would land, worked out once for the duplicate
    // class's relocation stage, the size classes, the flow leg and the
    // tombstone leg (F3)
    let applied = applied::apply(env);
    let text = applied.as_ref().ok();
    let probed = probe::probed(root, env, text);
    // B4 suppression consults the feed BEFORE this event lands in it;
    // it shapes the warn INJECTION only — deny/ask are enforcement,
    // not context bloat, and repeat every time they hold
    let enforced = matches!(mode.as_str(), "deny" | "ask");
    let seen =
        |rule| !enforced && crate::hookio::already_warned(root, &env.session_id, rule, file_path);
    let (dup_seen, budget_seen) = (seen("probe"), seen("budget"));
    let mut reasons = Vec::new();
    let refusing = probed.refusing();
    if !refusing.is_empty() && !dup_seen {
        reasons.push(probe::reason(file_path, &refusing));
    }
    let sized = budget::size_classes(root, env, cfg.as_ref(), text, &mode, budget_seen);
    reasons.extend(sized.budget);
    let mut own = Tiered::observe(root, env, cfg.as_ref(), text);
    let spoken = sized.tiered.into_iter().chain(own.spoken()).collect();
    let decided = emit_reasons(root, &mode, reasons, spoken, broken);
    if let Some(p) = own.flow {
        feed(root, env, p.line);
    }
    let line = probe::line(env, &probed, (&mode, decided), applied.as_ref().err());
    feed(root, env, line);
    for line in sized.lines {
        feed(root, env, line);
    }
    tombstone::record(root, env, own.tomb, decided);
    cancel::record(root, env, own.cancel, decided);
    ExitCode::SUCCESS
}

/// What a class leg that speaks at its own tier leaves for the hook:
/// the feed line to append once the decision is known, and what it says
/// (one sentence for tombstone, one per kind for cancel).
pub(super) struct Pending<S> {
    pub line: serde_json::Value,
    pub speak: S,
}

/// The classes that speak at their OWN tiers (`[tombstone] tier`,
/// `[flow] tier`, each cancel kind's) and leave their own feed lines: the
/// tombstone and cancel lines wait for the decision and record it as
/// `applied`; the flow line lands ahead of the probe's, so the probe
/// line stays the event's.
#[derive(Default)]
struct Tiered {
    tomb: Option<tombstone::Pending>,
    flow: Option<flow::Pending>,
    cancel: Option<cancel::Pending>,
}

impl Tiered {
    fn observe(
        root: &Path,
        env: &Envelope,
        cfg: Option<&(Config, Fence)>,
        applied: Option<&applied::Applied>,
    ) -> Self {
        let (c, fence) = cfg.map_or((None, Fence::None), |(c, f)| (Some(c), *f));
        let Some(a) = applied else {
            return Self::default();
        };
        // one flow judgment per side, read by the flow leg and the
        // cancel leg alike (plan v2.36 step 6)
        let sides = flow::sides(root, env, c, &a.text);
        Self {
            tomb: tombstone::observe(root, env, c, fence, &a.text),
            flow: sides.as_ref().and_then(|s| flow::observe(env, c, s)),
            cancel: cancel::observe(root, env, cfg, &a.text, sides.as_ref()),
        }
    }

    fn spoken(&mut self) -> impl Iterator<Item = (&'static str, Said)> {
        let tomb = self.tomb.as_mut().and_then(|p| p.speak.take());
        let cancel = self.cancel.as_mut().map(|p| std::mem::take(&mut p.speak));
        let cancel = cancel.unwrap_or_default();
        let flow = self.flow.as_mut().and_then(|p| p.spoken(&cancel.lines));
        tomb.into_iter().chain(flow).chain(cancel.said)
    }
}

/// Fired reasons → one decision line, at the STRONGEST tier among
/// the rules that fired: the two promoted classes carry the class
/// mode, the zone rule (v2.7 ①, opt-in) its own mapped tier and the
/// tombstone class its own declared one (`tiered`) — a zone warn
/// never rides a deny-class escalator, nor the reverse.
/// A BROKEN ce.toml still fails open (a typo must never brick an
/// edit) but not SILENT: the decision surfaces as a visible warn
/// naming the config error (review C2). Split from decide() at the
/// E01 line. Returns the tier it decided at (`observe` when nothing
/// was emitted) — the tombstone leg records whether its write went
/// through. The sentences are asked of the core only once a line is
/// going out (speech.rs): an observe decision prints nothing, so it
/// asks nothing.
fn emit_reasons<'a>(
    root: &Path,
    mode: &'a str,
    class_reasons: Vec<Said>,
    tiered: Vec<(&'static str, Said)>,
    broken: Option<String>,
) -> &'a str {
    let rank = |t: &str| {
        crate::config::TIERS
            .iter()
            .position(|x| *x == t)
            .unwrap_or(0)
    };
    let mut tier = if class_reasons.is_empty() {
        "observe"
    } else {
        mode
    };
    let mut reasons = class_reasons;
    for (t, why) in tiered {
        if rank(t) > rank(tier) {
            tier = t;
        }
        reasons.push(why);
    }
    // a broken ce.toml is a visible degradation (A9f) even when no
    // rule fired — the early return used to swallow the notice
    // exactly when it was the ONLY thing to say (batch-7 defect
    // sweep)
    if reasons.is_empty() && broken.is_none() {
        return "observe";
    }
    if let Some(e) = broken {
        reasons.push(Said::ConfigUnreadable(e));
        emit_decision("warn", || speech::phrase(root, &reasons));
        return "warn";
    }
    emit_decision(tier, || speech::phrase(root, &reasons));
    tier
}

/// §4.4 B4: every injected reason rides the warn token budget (the
/// clip marker points at the observe feed, where the full record
/// already lives). Applied at the one emission throat.
fn clipped(reason: &str) -> String {
    crate::hookio::clip(reason, crate::hookio::WARN_BUDGET_TOKENS)
}

// The hard-budget rule class lives in budget.rs (split at the
// 300-line dogfood wall), where scope is judged BEFORE any read; the
// duplicate probe and its novel filter in probe.rs.

/// Decision JSON on stdout — the exact shape proven by cc-enforcer's
/// working hooks (allow carries the reason as a visible warning). The
/// reason is phrased only when a line goes out.
fn emit_decision(mode: &str, reason: impl FnOnce() -> String) {
    let decision = match mode {
        "deny" => "deny",
        "ask" => "ask",
        "warn" => "allow",
        _ => return, // observe: log only, no output
    };
    let payload = serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": decision,
            "permissionDecisionReason": clipped(&reason()),
        }
    });
    println!("{payload}");
}

/// Every line this hook and its PostToolUse leg write, stamped with
/// the tool call's identity when the envelope carries one (0.11.0): a
/// `settled` line names the same id, so a reader joins a decision left
/// to the person with what the person did (settle.rs, the tombstone
/// leg's session union).
/// A recorded line's `applied`, once the hook has decided at
/// `decided`: true when the write goes through, false under deny (that
/// write changed nothing), null under ask — the person decides, and the
/// PostToolUse leg records what (settle.rs).
fn applied_of(decided: &str) -> serde_json::Value {
    match decided {
        "deny" => serde_json::json!(false),
        "ask" => serde_json::Value::Null,
        _ => serde_json::json!(true),
    }
}

fn feed(root: &Path, env: &Envelope, mut line: serde_json::Value) {
    if !env.tool_use_id.is_empty() {
        line["tool_use_id"] = serde_json::json!(env.tool_use_id);
    }
    crate::hookio::observe_append(root, Some(&env.session_id), line);
}
