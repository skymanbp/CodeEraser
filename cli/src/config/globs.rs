//! The load throat's glob check (split from config.rs at the
//! 300-line line, plan v2.36 step 5): every glob ce.toml declares
//! compiles in the one dialect before any reader judges.

use std::path::Path;

impl super::Config {
    /// Every ce.toml glob — the exclude list, each class's globs,
    /// `[graph] entry_globs`, `[tombstone] ledger` — compiles at the
    /// load throat in the one dialect (scan::globs), so a pattern the
    /// dialect would silently drop or misread (a `#` comment, an
    /// escaped `\\`, a `!`) is a named error with the fix in it before
    /// any reader judges.
    pub(super) fn globs_fault(&self, root: &Path) -> Option<String> {
        use crate::scan::globs;
        let mut b = ignore::overrides::OverrideBuilder::new(root);
        let exclude = self
            .exclude
            .iter()
            .find_map(|g| globs::add_user_glob(&mut b, g, true, "exclude").err());
        let classes = || {
            self.rules.class.iter().find_map(|c| {
                let what = format!("[[rules.class]] {:?}", c.name);
                globs::compile_inclusions(root, &c.globs, &what).err()
            })
        };
        let entries = || {
            globs::compile_inclusions(root, &self.graph.entry_globs, "[graph] entry_globs").err()
        };
        let ledger =
            || globs::compile_inclusions(root, &self.tombstone.ledger, "[tombstone] ledger").err();
        exclude.or_else(classes).or_else(entries).or_else(ledger)
    }
}
