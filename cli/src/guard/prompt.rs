//! The UserPromptSubmit leg (plan v2.36 step 2; booklet
//! residue-track.md §4.1–§4.3): `ce prompt --hook`. It reads the
//! prompt in memory (tombstone::instruct), and appends at most one
//! `instruct` line to the observe feed — fnv1a64 keys, char counts,
//! kind and shape masks and counters, never a spelling, an excerpt or
//! the prompt's length. It measures only: no verdict reads the line yet.
//!
//! UserPromptSubmit adds stdout to the model's context and exit 2
//! blocks the prompt, so this leg prints nothing and exits 0 on every
//! path. The prompt goes to the reading and the revocation reading and
//! nowhere else: the envelope type derives no Debug, and a panic inside
//! the reading is caught with the panic hook silenced first — a str
//! slicing panic message quotes the string it sliced.

use crate::hookio::{gated_envelope, observe_append, session_lines};
use crate::tombstone::instruct::{self, Declared, Live, Reading};
use crate::tombstone::{INSTRUCT_REV, Policy};
use serde::Deserialize;
use serde_json::{Value, json};
use std::cell::OnceCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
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
    let live = live(&root, &env.session_id);
    std::panic::set_hook(Box::new(|_| {}));
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let index = Index::new(root.join(crate::dedup::INDEX_REL));
        let reading = instruct::read(&env.prompt, &policy, &index);
        let revoked = instruct::revoked(&env.prompt, &live, &reading);
        (reading, revoked, index.built())
    }));
    if let Ok((reading, revoked, symbols)) = read {
        record(&root, &env.session_id, &reading, &revoked, symbols);
    }
    ExitCode::SUCCESS
}

/// The session's live instruction keys: its earlier `instruct` lines
/// folded in feed order — `names` and `wide` join, `revoked` leave.
fn live(root: &Path, session: &str) -> Live {
    let mut live = Live::default();
    let lines = session_lines(root, session);
    for line in lines.iter().filter(|l| l["event"] == "instruct") {
        let rows = |k: &str| line[k].as_array().cloned().unwrap_or_default();
        for row in rows("names") {
            live.keys.extend(row[0].as_u64());
        }
        for row in rows("wide") {
            if let (Some(k), Some(c)) = (row[0].as_u64(), row[1].as_u64()) {
                live.keys.insert(k);
                live.wide.entry(c as usize).or_default().insert(k);
            }
        }
        for k in rows("revoked").iter().filter_map(Value::as_u64) {
            live.keys.remove(&k);
            live.wide.values_mut().for_each(|s| {
                s.remove(&k);
            });
        }
    }
    live.wide.retain(|_, s| !s.is_empty());
    live
}

/// The `instruct` line, when the prompt read a frame, kept a sentence
/// or revoked a key: names split into ASCII-keyed rows and single-run
/// wide rows, each ascending by key.
fn record(root: &Path, session: &str, r: &Reading, revoked: &[u64], symbols: bool) {
    if r.frames + r.kept + revoked.len() == 0 {
        return;
    }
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
    let mut line = json!({
        "event": "instruct", "rev": INSTRUCT_REV,
        "names": names, "wide": wide, "revoked": revoked,
        "frames": r.frames, "kept": r.kept, "refused": r.refused,
        "index": if symbols { "symbols" } else { "none" },
    });
    if r.clipped {
        line["clipped"] = json!(true);
    }
    observe_append(root, Some(session), line);
}

/// The repository's declared units, read from the index's `symbols`
/// table on the first question and never written: a read-only open, no
/// create, no migration, no rebuild. A missing file, a schema this
/// binary does not know, or any failed read = no index (`none`).
struct Index {
    db: PathBuf,
    set: OnceCell<Option<HashSet<u64>>>,
}

impl Index {
    fn new(db: PathBuf) -> Self {
        Index {
            db,
            set: OnceCell::new(),
        }
    }

    fn set(&self) -> Option<&HashSet<u64>> {
        self.set.get_or_init(|| declared(&self.db).ok()).as_ref()
    }

    /// Whether the set was asked for and read.
    fn built(&self) -> bool {
        self.set.get().is_some_and(Option::is_some)
    }
}

impl Declared for Index {
    fn declares(&self, key: u64) -> bool {
        self.set().is_some_and(|s| s.contains(&key))
    }

    fn any(&self) -> bool {
        self.set().is_some_and(|s| !s.is_empty())
    }
}

/// The key of every declared unit's name: names::key of the name the
/// mention census reads off a symbol key (mention::name::mention_name,
/// by the symbol's file); keys with no such name are skipped. The index
/// must be current to this binary (dedup::schema::schema_current, its
/// read-only half: the version and the cache key); otherwise none.
fn declared(db: &Path) -> anyhow::Result<HashSet<u64>> {
    use rusqlite::{Connection, OpenFlags};
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(db, flags)?;
    conn.pragma_update(None, "busy_timeout", 200)?;
    let params = crate::dedup::Params::default();
    anyhow::ensure!(
        crate::dedup::schema::schema_current(&conn, params)?,
        "unknown schema"
    );
    let mut stmt =
        conn.prepare("SELECT f.path, s.key FROM symbols s JOIN files f ON f.id = s.file_id")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut out = HashSet::new();
    for row in rows {
        let (rel, key) = row?;
        if let Some(name) = crate::mention::name::mention_name(&rel, &key) {
            out.insert(crate::tombstone::names::key(&name));
        }
    }
    Ok(out)
}
