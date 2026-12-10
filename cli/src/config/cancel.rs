//! The cancel class's own table, `[cancel]` (plan v2.36 step 5; the
//! class itself measures in cli/src/cancel). Three keys:
//!
//! - `tier` — the whole class's hook tier: off / observe / warn / deny.
//!   Undeclared, each kind judges at its own factory tier — the core's
//!   table (CE.Cancel.Factory, the package's `factory`), set per kind by
//!   the kind's own record (docs/FPR-RESIDUE.md, plan v2.36 step 7). A
//!   declared tier runs every kind at it. `off` = not measured: no leg
//!   reads a file for the kind, parses one or writes a line — the
//!   one-line way back is `tier = "off"`. `ask` is not offered: the
//!   class decides by the budget, and a person asked about a
//!   commented-out line has nothing the budget did not say.
//! - `kinds` — `[cancel.kinds]`, kind name to tier: a kind named there
//!   judges at that tier whatever `tier` says, so a project turns one
//!   kind up or down without carrying the other four. A name that is no
//!   kind is refused at load by name.
//! - `budget` — sites one changeset may carry before the class's
//!   condition holds, one number for the class, compared by the core per
//!   tier group (cancel/1): the deny kinds' sites block past it, the
//!   warn-or-deny kinds' sites are said past it. Undeclared, the factory
//!   value 0 — whether or not a tier is declared.
//!
//! Every key is a knob of the canonical form (config/canonical.rs): a
//! kind declared at its factory tier, under no declared `tier`, is
//! silence; anything else moves `knobs_digest` by name.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The tiers the class takes once declared, `off` first.
pub const CANCEL_TIERS: [&str; 4] = ["off", "observe", "warn", "deny"];

/// One kind's tier as a leg carries it: None = off, not measured.
pub type KindTier = Option<&'static str>;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct CancelCfg {
    pub tier: Option<String>,
    pub kinds: BTreeMap<String, String>,
    pub budget: Option<u32>,
}

impl CancelCfg {
    /// The load-throat refusal: a tier outside the four, in `tier` or in
    /// `[cancel.kinds]`, and a kind name the core does not judge, each
    /// refused by name. The names are the package's: with no package
    /// nothing can measure, and every judging road refuses that by name.
    pub(crate) fn fault(&self) -> Option<String> {
        let bad = |t: &str| !CANCEL_TIERS.contains(&t);
        if let Some(t) = self.tier.as_deref().filter(|t| bad(t)) {
            return Some(format!(
                "ce.toml [cancel] tier {t:?}: expected one of {}",
                CANCEL_TIERS.join(" | ")
            ));
        }
        let names: Option<Vec<&str>> = crate::tables::load()
            .ok()
            .map(|p| p.factory.cancel.kinds.iter().map(|(n, _)| *n).collect());
        self.kinds.iter().find_map(|(name, t)| {
            if names
                .as_ref()
                .is_some_and(|ns| !ns.contains(&name.as_str()))
            {
                let known = names.as_deref().unwrap_or_default().join(" | ");
                return Some(format!(
                    "ce.toml [cancel.kinds] {name:?}: no such kind (one of {known})"
                ));
            }
            bad(t).then(|| {
                format!(
                    "ce.toml [cancel.kinds] {name} = {t:?}: expected one of {}",
                    CANCEL_TIERS.join(" | ")
                )
            })
        })
    }

    /// Each judged kind's tier, in kind-code order: `[cancel.kinds]`,
    /// else the declared `tier`, else the factory value. Valid by load.
    pub fn tiers(&self) -> Vec<KindTier> {
        let declared = self.tier.as_deref();
        factory()
            .kinds
            .iter()
            .map(|&(name, shipped)| {
                let t = (self.kinds.get(name).map(String::as_str))
                    .or(declared)
                    .unwrap_or(shipped);
                kind_tier(t)
            })
            .collect()
    }

    /// The class budget — declared, or the factory value.
    pub fn budget(&self) -> u32 {
        self.budget.unwrap_or(factory().budget)
    }

    /// The tiers as the doctor shows them: `name tier` for every kind
    /// that is on, comma-joined, or `off` when none is.
    pub fn shown(&self) -> String {
        let on: Vec<String> = (factory().kinds.iter().zip(self.tiers()))
            .filter_map(|(&(name, _), t)| t.map(|t| format!("{name} {t}")))
            .collect();
        match on.is_empty() {
            true => "off".to_string(),
            false => on.join(", "),
        }
    }

    /// The table as the class judges it when nothing is declared, for
    /// the canonical form: the factory budget, and — only while no class
    /// `tier` is declared, since a declared one changes what a kind left
    /// out means — every kind at its factory tier.
    pub(crate) fn effective(declared: &CancelCfg) -> Self {
        let kinds = match declared.tier {
            Some(_) => BTreeMap::new(),
            None => (factory().kinds.iter())
                .map(|&(n, t)| (n.to_string(), t.to_string()))
                .collect(),
        };
        Self {
            tier: None,
            budget: Some(factory().budget),
            kinds,
        }
    }
}

/// A tier word as a leg carries it; `off` (or a word outside the four,
/// unreachable behind the load) = None.
fn kind_tier(t: &str) -> KindTier {
    CANCEL_TIERS
        .iter()
        .find(|c| **c == t && t != "off")
        .copied()
}

/// The class's factory rows (the core's, read off the package).
pub fn factory() -> &'static crate::tables::CancelFactory {
    &crate::tables::get().factory.cancel
}

#[cfg(test)]
#[path = "../../tests/unit/config/cancel.rs"]
mod tests;
