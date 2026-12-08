//! The cancel class's own table, `[cancel]` (plan v2.36 step 5; the
//! class itself measures in cli/src/cancel). Two keys:
//!
//! - `tier` — the whole class's hook tier: observe / warn / deny.
//!   Every kind's factory value is off, because the records the class
//!   was measured on held no true site of either kind
//!   (docs/FPR-RESIDUE.md): undeclared, no leg reads a file for it,
//!   parses one or writes a line. A declared tier runs the whole class
//!   at that tier. A kind gains a factory value of its own only when
//!   its own record earns one. `ask` is not offered: the class decides
//!   by the budget, and a person asked about a commented-out line has
//!   nothing the budget did not say.
//! - `budget` — sites one changeset may carry before the class's
//!   condition holds (`sites > budget`, judged in the core over
//!   cancel/1). Absent = the condition is never evaluated and the
//!   class is feed-only, as `[tombstone] budget` is.
//!
//! Both keys are knobs of the canonical form (config/canonical.rs):
//! the effective default of each is absent, so a repository without a
//! `[cancel]` table keeps its `knobs_digest`, and a declared key moves
//! it by name.

use serde::{Deserialize, Serialize};

/// The tiers the class takes once declared.
pub const CANCEL_TIERS: [&str; 3] = ["observe", "warn", "deny"];

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct CancelCfg {
    pub tier: Option<String>,
    pub budget: Option<u32>,
}

impl CancelCfg {
    /// The load-throat refusal: a tier outside the three is refused by
    /// name, as `[tombstone] tier` is.
    pub(crate) fn fault(&self) -> Option<String> {
        match self.tier.as_deref() {
            Some(t) if !CANCEL_TIERS.contains(&t) => Some(format!(
                "ce.toml [cancel] tier {t:?}: expected one of {}",
                CANCEL_TIERS.join(" | ")
            )),
            _ => None,
        }
    }

    /// The class's tier as a decision carries it, or None: the class
    /// is off. Valid by load (`fault`).
    pub fn tier(&self) -> Option<&'static str> {
        let declared = self.tier.as_deref()?;
        CANCEL_TIERS.iter().find(|t| **t == declared).copied()
    }

    /// The tier as the doctor shows it: the declared one, or `off`.
    pub fn shown(&self) -> &'static str {
        self.tier().unwrap_or("off")
    }
}

#[cfg(test)]
#[path = "../../tests/unit/config/cancel.rs"]
mod tests;
