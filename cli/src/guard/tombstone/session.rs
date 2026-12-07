//! The PreToolUse leg's session union (split from tombstone.rs at plan
//! v2.36 step 3, ahead of the 300-line wall): the erased keys earlier
//! edits of the session left in the feed, as the measurement binds
//! them.

use crate::tombstone::{self, Policy, Session};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The session's erased keys as its earlier `tombstone` lines left
/// them, folded in feed order: a line's erased keys join the union,
/// the keys it revived (declared again on its after side) leave it,
/// a line whose write never reached the tree (`landed`) did neither —
/// that erasure never happened — and a key some file it was erased
/// from declares again ON DISK leaves it too (plan v2.30 step 5b): a
/// `git checkout` or another tool restored the name outside the hook
/// path, no feed line could see it, and a `(no X)` must not bind a
/// name the tree carries. A line's `erased_wide` keys (one wide run,
/// with their char count) join the union's wide map under the same
/// rules, so a later edit finds them inside a longer run
/// (instruct::wide_hits). Each list is capped at tombstone::HASH_CAP;
/// the union is as wide as the feed window.
pub(super) fn keys(lines: &[Value], policy: &Policy) -> Session {
    let mut keys = BTreeSet::new();
    let mut wide: BTreeMap<u64, usize> = BTreeMap::new();
    let mut erased_in: BTreeMap<u64, BTreeSet<String>> = BTreeMap::new();
    let settled: BTreeSet<&str> = lines
        .iter()
        .filter(|v| v["event"] == "settled")
        .filter_map(|v| v["tool_use_id"].as_str())
        .collect();
    for v in lines {
        if v["event"] != "tombstone" || !landed(v, &settled) {
            continue;
        }
        for k in hashes(&v["revived_hashes"]) {
            keys.remove(&k);
            wide.remove(&k);
        }
        let file = v["file"].as_str().unwrap_or_default();
        let erased = hashes(&v["erased_hashes"]).map(|k| (k, None));
        let erased_wide = wide_rows(&v["erased_wide"]).map(|(k, c)| (k, Some(c)));
        for (k, chars) in erased.chain(erased_wide) {
            keys.insert(k);
            wide.extend(chars.map(|c| (k, c)));
            erased_in.entry(k).or_default().insert(file.to_string());
        }
    }
    let restored = restored_on_disk(&keys, &erased_in, policy);
    let mut out = Session::default();
    for k in keys.difference(&restored) {
        out.keys.insert(*k);
        if let Some(&c) = wide.get(k) {
            out.wide.entry(c).or_default().insert(*k);
        }
    }
    out
}

/// The `[key, chars]` pairs of a JSON array (anything else = none).
fn wide_rows(v: &Value) -> impl Iterator<Item = (u64, usize)> + '_ {
    v.as_array().into_iter().flatten().filter_map(|r| {
        let c = r[1].as_u64()?;
        Some((r[0].as_u64()?, c as usize))
    })
}

/// Whether a `tombstone` line's write reached the tree: the hook let
/// it through (`applied` true), or left it to the person (`applied`
/// null) and the PostToolUse leg then recorded the tool running under
/// the same `tool_use_id` — a `settled` line, which lands after the
/// tombstone line and so is gathered first. A denied write, and an
/// asked one no `settled` line answers, erased nothing.
fn landed(v: &Value, settled: &BTreeSet<&str>) -> bool {
    match v["applied"].as_bool() {
        Some(applied) => applied,
        None => v["tool_use_id"]
            .as_str()
            .is_some_and(|id| settled.contains(id)),
    }
}

/// The union keys one of their erasing files declares again right now
/// — restored outside the hook, which the feed cannot record. One
/// bounded read per file (texts::read_capped, as every side is read);
/// a file that cannot be read — deleted, binary, past the cap — or
/// that no judged language claims restores nothing.
fn restored_on_disk(
    keys: &BTreeSet<u64>,
    erased_in: &BTreeMap<u64, BTreeSet<String>>,
    policy: &Policy,
) -> BTreeSet<u64> {
    let mut declared: BTreeMap<&str, BTreeSet<u64>> = BTreeMap::new();
    let mut out = BTreeSet::new();
    for k in keys {
        for file in erased_in.get(k).into_iter().flatten() {
            let now = declared.entry(file.as_str()).or_insert_with(|| {
                let path = Path::new(file);
                crate::scan::lang::Lang::judged_path(path)
                    .zip(tombstone::texts::read_capped(path))
                    .map(|(lang, text)| tombstone::declared_keys(&text, lang, policy))
                    .unwrap_or_default()
            });
            if now.contains(k) {
                out.insert(*k);
                break;
            }
        }
    }
    out
}

/// The u64s of a JSON array (anything else = none).
fn hashes(v: &Value) -> impl Iterator<Item = u64> + '_ {
    v.as_array().into_iter().flatten().filter_map(Value::as_u64)
}
