//! The UserPromptSubmit leg (plan v2.36 step 2; booklet
//! residue-track.md §4.1–§4.4): `ce prompt --hook`. It reads the
//! prompt in memory (tombstone::instruct), and appends at most one
//! `instruct` line to the observe feed — fnv1a64 keys, char counts,
//! kind and shape masks and counters, never a spelling, an excerpt or
//! the prompt's length. While the session holds a live key it writes
//! one line for every prompt, a TICK (empty tables, zero counters)
//! when the prompt itself records nothing: the lines are the clock an
//! instruction's lifetime is counted in (instruct::Live::fold). A
//! prompt past `instruct_prompt_sentences` sentences reads nothing
//! (instruct::read); the tick it may leave carries `"long": true`.
//!
//! UserPromptSubmit adds stdout to the model's context and exit 2
//! blocks the prompt, so this leg prints nothing and exits 0 on every
//! path. The prompt goes to the reading and the revocation reading and
//! nowhere else: the envelope type derives no Debug, and a panic inside
//! the reading is caught with the panic hook silenced first — a str
//! slicing panic message quotes the string it sliced.

use crate::hookio::{gated_envelope, observe_append, session_lines};
use crate::tombstone::declared::Index;
use crate::tombstone::instruct::{self, Live, Reading};
use crate::tombstone::vocab::v;
use crate::tombstone::{INSTRUCT_REV, Policy};
use serde::Deserialize;
use serde_json::json;
use std::path::Path;
use std::process::ExitCode;

/// The UserPromptSubmit envelope, the fields this leg reads.
#[derive(Deserialize, Default)]
#[serde(default)]
struct PromptEnvelope {
    hook_event_name: String,
    cwd: String,
    session_id: String,
    prompt: String,
}

/// Entry point for `ce prompt --hook`: the hooks' gate, then the
/// reading — unless `[tombstone] instructions = false`, or ce.toml does
/// not load (a declined reading is not overridden by a typo elsewhere
/// in the file). Exit 0 always.
pub fn run_hook() -> ExitCode {
    let gated = gated_envelope("UserPromptSubmit", |e: &PromptEnvelope| {
        (&e.hook_event_name, &e.cwd)
    });
    let Some((env, root)) = gated else {
        return ExitCode::SUCCESS;
    };
    let Ok(cfg) = crate::config::Config::load(&root) else {
        return ExitCode::SUCCESS;
    };
    if !cfg.tombstone.instructions() {
        return ExitCode::SUCCESS;
    }
    let policy = Policy::of(&root, &cfg);
    let lines = session_lines(&root, &env.session_id);
    let live = Live::fold(&lines, v().instruct_live_prompts);
    std::panic::set_hook(Box::new(|_| {}));
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let index = Index::of(&root);
        let reading = instruct::read(&env.prompt, &policy, &index);
        let revoked = instruct::revoked(&env.prompt, &live, &reading);
        (reading, revoked, index.built())
    }));
    // a line when the prompt records something (an avoid frame not
    // opening its clause records its refusals), or a tick while a key is
    // live (instruct::Live::ticks)
    let recorded = |r: &Reading, gone: &[u64]| r.frames + r.not_initial + r.kept + gone.len() > 0;
    if let Ok((reading, revoked, symbols)) = read
        && (recorded(&reading, &revoked) || live.ticks())
    {
        record(&root, &env.session_id, &reading, &revoked, symbols);
    }
    ExitCode::SUCCESS
}

/// The `instruct` line: the half the fold reads (instruct::line) and
/// the reading's counters.
fn record(root: &Path, session: &str, r: &Reading, revoked: &[u64], symbols: bool) {
    let mut line = instruct::line(r, revoked);
    line["rev"] = json!(INSTRUCT_REV);
    line["frames"] = json!(r.frames);
    line["kept"] = json!(r.kept);
    line["refused"] = json!(r.refused);
    line["index"] = json!(if symbols { "symbols" } else { "none" });
    if r.clipped {
        line["clipped"] = json!(true);
    }
    if r.long {
        line["long"] = json!(true);
    }
    observe_append(root, Some(session), line);
}
