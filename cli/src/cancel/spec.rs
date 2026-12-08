//! The cancel family's per-language tables (plan v2.36 step 5): each
//! language's `[cancel]` table in CE.Lang.Cancel, read off `tables/1`
//! (crate::tables), a misspelt key refused by name when the package is
//! read. They are not flow rules, so they live apart from the flow
//! tables; what each row means is documented at the data.

use crate::flow::pos::Pos;
use crate::scan::lang::Lang;
use serde::Deserialize;

/// One language's cancel table.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CancelSpec {
    /// Kind 0: a string literal that is a whole statement, `(parent
    /// kind, node kind)` — inert, as a comment is.
    pub inert_string: Vec<(String, String)>,
    /// Kind 4: `(class, node kind, operand, head)` read on a body's
    /// top-level statement.
    pub stub_statements: Vec<(String, String, String, String)>,
    /// Kind 4: `(holder kind, position, word)` on a unit's
    /// ancestor-or-self chain — a signature a contract fixes.
    pub fixed_signature: Vec<(String, Pos, String)>,
}

/// The table of a language the package gives one; None for the rest.
pub fn spec(lang: Lang) -> Option<&'static CancelSpec> {
    crate::tables::get().cancel.get(lang)?.as_ref()
}
