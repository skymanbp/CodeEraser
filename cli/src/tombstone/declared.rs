//! The repository's declared units by name key, as the instruction
//! reading asks for them (instruct::Declared): read from the index's
//! `symbols` table on the first question and never written. Moved out of
//! the prompt hook (plan v2.36 step 3): `ce commitmsg` reads its subject
//! line through the same set.

use super::instruct::Declared;
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

/// The declared units of one repository: a read-only open, no create,
/// no migration, no rebuild. A missing file, a schema this binary does
/// not know, or any failed read = no index (`none`).
pub struct Index {
    db: PathBuf,
    set: OnceCell<Option<HashSet<u64>>>,
}

impl Index {
    /// The index of the repository at `root` (crate::dedup::INDEX_REL).
    pub fn of(root: &Path) -> Self {
        Index {
            db: root.join(crate::dedup::INDEX_REL),
            set: OnceCell::new(),
        }
    }

    fn set(&self) -> Option<&HashSet<u64>> {
        self.set.get_or_init(|| declared(&self.db).ok()).as_ref()
    }

    /// Whether the set was asked for and read.
    pub fn built(&self) -> bool {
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

/// The index's declared names together with keys a changeset erased:
/// `ce commitmsg`'s subject line names what the staged change removed
/// as much as what the repository declares. Either non-empty = `any`.
pub struct WithErased<'a> {
    pub index: &'a Index,
    pub erased: &'a BTreeSet<u64>,
}

impl Declared for WithErased<'_> {
    fn declares(&self, key: u64) -> bool {
        self.erased.contains(&key) || self.index.declares(key)
    }

    fn any(&self) -> bool {
        !self.erased.is_empty() || self.index.any()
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
            out.insert(super::names::key(&name));
        }
    }
    Ok(out)
}
