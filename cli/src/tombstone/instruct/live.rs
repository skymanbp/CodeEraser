//! The live instruction set (plan v2.36 step 3, brief §2; booklet
//! residue-track.md §4.4): ONE pure fold of a session's `instruct` feed
//! lines, in feed order, into the keys still alive — each with its kind
//! mask, its shapes mask, its char count when it is one wide run, and its
//! AGE, the number of `instruct` lines after the line that last
//! instructed it. While a key is live every prompt leaves exactly one
//! `instruct` line (the prompt hook's tick), so age counts prompts.
//!
//! A key is live iff no line revoked it after its last instruction and
//! its age is at most the limit (`instruct_live_prompts`): it binds the
//! prompt that gave it and that many prompts after it. Re-instructing a
//! live key renews it (age 0, masks or-ed); re-instructing an expired one
//! starts it afresh. A window that lost the birth line simply lacks the
//! key. The prompt hook, the PreToolUse leg and the Stop audit all read
//! the session through this fold.

use super::{AVOID, REMOVE, Reading};
use crate::tombstone::vocab::v;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// One live key.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LiveKey {
    /// REMOVE | AVOID, or-ed over the instructions that kept it alive.
    pub kind: u8,
    /// QUOTED | IDENT | DECLARED | GENERIC, or-ed likewise.
    pub shapes: u8,
    /// The char count when the name is one wide run.
    pub chars: Option<usize>,
    /// `instruct` lines after the one that last instructed it.
    pub age: usize,
}

/// The session's live instruction keys, and the wide ones again by char
/// count (the shape wide_hits slides).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Live {
    pub keys: BTreeMap<u64, LiveKey>,
    pub wide: BTreeMap<usize, BTreeSet<u64>>,
}

/// What a leg hands the measurement: the live keys whose shapes bind,
/// split by kind (a key instructed both ways is in both), and the wide
/// ones by char count.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Binding {
    pub remove: BTreeSet<u64>,
    pub avoid: BTreeSet<u64>,
    pub wide: BTreeMap<usize, BTreeSet<u64>>,
}

/// The wire's source bits of an instructed name (CE.Tombstone.Cost).
pub const SOURCE_REMOVE: u8 = 4;
pub const SOURCE_AVOID: u8 = 8;

impl Binding {
    /// The source bits `key` carries here: 4 remove | 8 avoid, 0 none.
    pub fn source(&self, key: u64) -> u8 {
        let bit = |set: &BTreeSet<u64>, b: u8| if set.contains(&key) { b } else { 0 };
        bit(&self.remove, SOURCE_REMOVE) | bit(&self.avoid, SOURCE_AVOID)
    }

    pub fn is_empty(&self) -> bool {
        self.remove.is_empty() && self.avoid.is_empty()
    }

    /// The distinct keys it binds (the feed's `instructed_live`).
    pub fn len(&self) -> usize {
        self.remove.union(&self.avoid).count()
    }

    /// The binding set a session's feed lines leave, under the shipped
    /// lifetime and bind shapes (`instruct_live_prompts`,
    /// `instruct_bind_shapes`): what the PreToolUse leg and the Stop
    /// audit hand the measurement.
    pub fn of_session(lines: &[Value]) -> Binding {
        let t = v();
        Live::fold(lines, t.instruct_live_prompts).binding(bind_shapes())
    }

    /// The binding set of one reading on its own (every name age 0):
    /// `ce commitmsg`'s subject line, which binds that run only.
    pub fn of_reading(r: &Reading) -> Binding {
        let mut live = Live::default();
        for n in &r.names {
            let key = LiveKey {
                kind: n.kind,
                shapes: n.shapes,
                chars: n.wide,
                age: 0,
            };
            live.insert(n.key, key);
        }
        live.binding(bind_shapes())
    }
}

/// The shapes whose names bind (`instruct_bind_shapes`, a mask of four
/// bits).
fn bind_shapes() -> u8 {
    u8::try_from(v().instruct_bind_shapes).unwrap_or(u8::MAX)
}

impl Live {
    /// The fold: `lines` are the session's feed lines in feed order
    /// (lines of other events are skipped), `limit` the lifetime in
    /// prompts.
    pub fn fold<'a>(lines: impl IntoIterator<Item = &'a Value>, limit: usize) -> Live {
        let mut born: BTreeMap<u64, (LiveKey, usize)> = BTreeMap::new();
        let mut n = 0;
        for line in lines.into_iter().filter(|l| l["event"] == "instruct") {
            for (k, key) in instructed(line) {
                let merged = match born.get(&k) {
                    Some((old, at)) if n - at <= limit => LiveKey {
                        kind: old.kind | key.kind,
                        shapes: old.shapes | key.shapes,
                        ..key
                    },
                    _ => key,
                };
                born.insert(k, (merged, n));
            }
            for k in rows(line, "revoked").iter().filter_map(Value::as_u64) {
                born.remove(&k);
            }
            n += 1;
        }
        let mut live = Live::default();
        for (k, (key, at)) in born {
            let age = n - 1 - at;
            if age <= limit {
                live.insert(k, LiveKey { age, ..key });
            }
        }
        live
    }

    /// Add one key (its char count, when any, joins `wide`).
    pub fn insert(&mut self, k: u64, key: LiveKey) {
        if let Some(c) = key.chars {
            self.wide.entry(c).or_default().insert(k);
        }
        self.keys.insert(k, key);
    }

    /// Whether this prompt must leave a line even with nothing to
    /// record (a tick): some key is live before it. Its tick makes the
    /// key's age one more — the tick that takes a key past the limit is
    /// the line that records its expiry.
    pub fn ticks(&self) -> bool {
        !self.keys.is_empty()
    }

    /// The binding set: live keys whose shapes intersect `bind_shapes`
    /// (a GENERIC-only name is live and binds nothing).
    pub fn binding(&self, bind_shapes: u8) -> Binding {
        let mut out = Binding::default();
        for (&k, key) in self
            .keys
            .iter()
            .filter(|(_, k)| k.shapes & bind_shapes != 0)
        {
            if key.kind & REMOVE != 0 {
                out.remove.insert(k);
            }
            if key.kind & AVOID != 0 {
                out.avoid.insert(k);
            }
            if let Some(c) = key.chars {
                out.wide.entry(c).or_default().insert(k);
            }
        }
        out
    }
}

/// The half of an `instruct` line the fold reads, from one reading and
/// the keys the prompt revoked: names split into ASCII-keyed rows
/// `[key, kind, shapes]` and single-run wide rows `[key, chars, kind,
/// shapes]`, each ascending by key (a tick's are empty). The prompt hook
/// adds its counters; the replay hands the fold this half alone.
pub fn line(r: &Reading, revoked: &[u64]) -> Value {
    let names: Vec<Value> = r
        .names
        .iter()
        .filter(|n| n.wide.is_none())
        .map(|n| json!([n.key, n.kind, n.shapes]))
        .collect();
    let wide: Vec<Value> = r
        .names
        .iter()
        .filter_map(|n| n.wide.map(|c| json!([n.key, c, n.kind, n.shapes])))
        .collect();
    json!({ "event": "instruct", "names": names, "wide": wide, "revoked": revoked })
}

/// The keys one `instruct` line instructs: `names` rows
/// `[key, kind, shapes]` and `wide` rows `[key, chars, kind, shapes]`.
fn instructed(line: &Value) -> Vec<(u64, LiveKey)> {
    let int = |r: &Value, i: usize| r[i].as_u64();
    let mut out = Vec::new();
    for r in rows(line, "names") {
        if let (Some(k), Some(kind), Some(shapes)) = (int(&r, 0), int(&r, 1), int(&r, 2)) {
            out.push((k, key(kind, shapes, None)));
        }
    }
    for r in rows(line, "wide") {
        let cols = (int(&r, 0), int(&r, 1), int(&r, 2), int(&r, 3));
        if let (Some(k), Some(c), Some(kind), Some(shapes)) = cols {
            out.push((k, key(kind, shapes, Some(c as usize))));
        }
    }
    out
}

fn key(kind: u64, shapes: u64, chars: Option<usize>) -> LiveKey {
    LiveKey {
        kind: kind as u8,
        shapes: shapes as u8,
        chars,
        age: 0,
    }
}

fn rows(line: &Value, k: &str) -> Vec<Value> {
    line[k].as_array().cloned().unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../tests/unit/tombstone/instruct/live.rs"]
mod tests;
