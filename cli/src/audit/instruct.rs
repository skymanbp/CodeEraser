//! The instruction source of the audit's tombstone leg (plan v2.36 step
//! 3, brief §4): which live instructed names the measurement binds. The
//! Stop audit reads the session the envelope names (instruct::Live, the
//! prompt hook's lines); `ce commitmsg` reads its own subject line as an
//! instruction (`Remove retry_count`), with the index's declared names
//! and the staged set's erased keys as what a plain phrase may name, and
//! binds it for that run only; `ce precommit` has no instruction source.
//! `[tombstone] instructions = false` binds nothing anywhere.

use super::tombstone::Changeset;
use crate::config::Config;
use crate::tombstone::declared::{Index, WithErased};
use crate::tombstone::instruct::{self, Binding};
use crate::tombstone::{PairText, Policy};
use std::path::Path;

/// The binding set of one audit event over its pairs.
pub(super) fn binding(
    root: &Path,
    set: &Changeset,
    pairs: &[PairText],
    cfg: Option<&Config>,
    policy: &Policy,
) -> Binding {
    if !cfg.is_none_or(|c| c.tombstone.instructions()) {
        return Binding::default();
    }
    match (set.message, set.session) {
        (Some(message), _) => subject(root, message, pairs, policy),
        (None, Some(session)) if set.event == "stop_audit" => {
            Binding::of_session(&crate::hookio::session_lines(root, session))
        }
        _ => Binding::default(),
    }
}

/// The message's subject (its first non-blank line) read as an
/// instruction: a plain phrase names a declared unit or a name the
/// staged change erased.
fn subject(root: &Path, message: &str, pairs: &[PairText], policy: &Policy) -> Binding {
    let Some(line) = message.lines().find(|l| !l.trim().is_empty()) else {
        return Binding::default();
    };
    let erased = crate::tombstone::erased_keys(pairs, policy);
    let index = Index::of(root);
    let declared = WithErased {
        index: &index,
        erased: &erased,
    };
    Binding::of_reading(&instruct::read(line, policy, &declared))
}
