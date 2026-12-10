//! The knob fingerprint's CANONICAL FORM (plan v2.18 step #14, O39):
//! the set of knobs whose effective value differs from the shipped
//! default, computed generically over the serialized `Config` against
//! the serialized effective default — never field by field.
//!
//! 6.0.0 hashed the whole serialized config, and that fingerprinted
//! the DOCUMENT rather than the judgment: every `Option` knob wrote
//! `null`, so adding an optional knob to the schema moved the digest
//! of every repo that never declared it, and `viol_cost = 10` (the
//! shipped value, spelled out) fingerprinted differently from silence
//! although both judge identically. The digest exists to stop a
//! config edit from moving the lines in silence; an edit that changes
//! no effective knob moved no line, and a knob nobody declared must
//! not move it the day it is declared. Four rules, applied to the
//! serde_json tree of the parsed config against the tree of the
//! effective default (`Config::default()` with the core's own
//! constants standing in for every absent score / trend / graph
//! knob, and every axis weighed as the core weighs one the table does
//! not name: the effective default weight, or 0 for an opt-in axis):
//!
//! 1. a `null` leaf is undeclared — dropped;
//! 2. a leaf equal to the default tree's leaf at the same path is a
//!    declaration of the shipped value — dropped (so a threshold
//!    spelled at its default is the same fingerprint as silence, and
//!    a later SHIPPED change of that default moves the digest of the
//!    repos that spelled it, by name, which is the ledger's job);
//! 3. an array is one value: compared whole against the default's
//!    (the exclude list, the classes, the entry globs), with rules 1
//!    and 4 applied INSIDE its objects — a class knob left absent is
//!    dropped there, so a new `ClassKnobs` option never moves a
//!    classed repo's digest, while a class knob spelled at the global
//!    line is kept: its default is inheritance, which is dynamic, not
//!    a constant, and the declaration shadows every later global edit;
//! 4. an object left empty says nothing — dropped;
//! 5. a class's `name` is a label — the uniqueness key at load and
//!    the tag in error text, reaching no threshold, no wire field
//!    and no rendered row — dropped, so a rename is silence (step
//!    #16, O42's open half); declaration ORDER, which is
//!    precedence, still counts through rule 3;
//! 6. the `[ui]` table is presentation — which language a sentence is
//!    spoken in moves no line — dropped whole (plan v2.29 step 9, O61);
//! 7. `[rules] file` and `[rules.pack]` are what the query family reads
//!    and judges, never a threshold — dropped whole (plan v2.31 step 2,
//!    plan v2.33), so switching a pack check on moves no baseline.
//!
//! What survives is hashed as JSON (serde_json's map is key-ordered,
//! so the bytes are canonical); an empty survivor is no fingerprint
//! at all — the shipped-default repo keeps the bytes it had before
//! the fence existed (K11).

use super::{CancelCfg, Config, FlowCfg, GraphCfg, TombstoneCfg, TrendCfg};
use serde_json::{Map, Value};

/// The shipped defaults as they are JUDGED: every optional score /
/// trend / graph knob carries the constant the core uses when the
/// row is absent (`score::knobs::core_defaults`, pinned live against
/// the core's echo), the tombstone class's factory tier and budget and
/// the cancel class's (the core's factory table, plan v2.36 step 7), the
/// flow tier its route default, so "declared at the default" and
/// "undeclared" serialize to the same leaf. `cfg` is the declared config:
/// whether a cancel kind's factory tier is the default depends on
/// whether a class `tier` was declared (CancelCfg::effective).
fn effective_default(cfg: &Config) -> Config {
    Config {
        score: crate::score::knobs::core_defaults(),
        trend: TrendCfg::core(),
        tombstone: TombstoneCfg::effective(),
        cancel: CancelCfg::effective(&cfg.cancel),
        flow: FlowCfg {
            tier: Some(super::FLOW_DEFAULT.into()),
        },
        graph: GraphCfg {
            scc_floor: Some(crate::score::knobs::core_scc_floor()),
            ..GraphCfg::default()
        },
        ..Config::default()
    }
}

/// The canonical tree of `cfg`: an object holding exactly the knobs
/// whose effective value differs from the shipped default, empty when
/// the config judges as the shipped default does.
pub fn canonical(cfg: &Config) -> Value {
    let mut declared = serde_json::to_value(cfg).expect("Config serializes");
    // rule 6: the console language is presentation, never a knob —
    // the `[ui]` table is dropped whole (plan v2.29 step 9, O61)
    if let Some(top) = declared.as_object_mut() {
        top.remove("ui");
    }
    // rule 7: the rules file is a path the query family reads, and the
    // rule pack is checks the query family judges — neither is a knob,
    // both dropped whole (plan v2.31 step 2; the pack plan v2.33)
    if let Some(rules) = declared.get_mut("rules").and_then(Value::as_object_mut) {
        rules.remove("file");
        rules.remove("pack");
    }
    // rule 5: the class name is a label, never a knob
    if let Some(classes) = declared
        .get_mut("rules")
        .and_then(|r| r.get_mut("class"))
        .and_then(Value::as_array_mut)
    {
        for class in classes {
            if let Some(fields) = class.as_object_mut() {
                fields.remove("name");
            }
        }
    }
    let mut shipped = serde_json::to_value(effective_default(cfg)).expect("Config serializes");
    shipped["score"]["weights"] = shipped_weights(cfg);
    prune(declared, Some(&shipped)).unwrap_or(Value::Object(Map::new()))
}

/// The per-axis weights the core judges with when the `[score.weights]`
/// table names none: an opt-in axis (the core's `optInAxes`, read from
/// the definition package's `limits.score_opt_in`; the dead axis since
/// the dead-file amendment) weighs 0, every other axis the effective
/// default weight — the declared `default_weight` or the core's. The
/// opt-in set is the core's definition; this side spells no axis.
fn shipped_weights(cfg: &Config) -> Value {
    let weight = cfg
        .score
        .default_weight
        .or(effective_default(cfg).score.default_weight)
        .expect("core default weight");
    let opt_in = crate::tables::get().limits.score_opt_in;
    Value::Object(
        crate::score::knobs::AXES
            .iter()
            .enumerate()
            .map(|(code, axis)| {
                let w = if opt_in.contains(&code) { 0 } else { weight };
                ((*axis).to_string(), Value::from(w))
            })
            .collect(),
    )
}

/// The four rules over one node: `shipped` is the default tree's node
/// at the same path, `None` inside arrays (rule 3).
pub(super) fn prune(node: Value, shipped: Option<&Value>) -> Option<Value> {
    match node {
        Value::Null => None,
        Value::Object(fields) => {
            let kept: Map<String, Value> = fields
                .into_iter()
                .filter_map(|(key, child)| {
                    let at = shipped.and_then(|s| s.get(&key));
                    prune(child, at).map(|v| (key, v))
                })
                .collect();
            (!kept.is_empty()).then_some(Value::Object(kept))
        }
        Value::Array(items) => {
            let inside: Vec<Value> = items
                .into_iter()
                .filter_map(|item| prune(item, None))
                .collect();
            let whole = Value::Array(inside);
            (shipped != Some(&whole)).then_some(whole)
        }
        leaf => (shipped != Some(&leaf)).then_some(leaf),
    }
}
