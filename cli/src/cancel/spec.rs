//! The cancel family's per-language tables (plan v2.36 steps 5 and 6):
//! each language's `[cancel]` table in CE.Lang.Cancel and
//! CE.Lang.CancelShapes, read off `tables/1` (crate::tables), a misspelt
//! key refused by name when the package is read. They are not flow
//! rules, so they live apart from the flow tables; what each row means
//! is documented at the data.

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
    /// Kind 1: `(node kind, text)`, '' = any text — a literally false
    /// condition.
    pub false_literals: Vec<(String, String)>,
    /// Kind 1: wrappers read through to their one named child.
    pub groups: Vec<String>,
    /// Kind 1: `(node kind, left, right, operator)` — a conjunction.
    pub conjunctions: Vec<(String, String, String, String)>,
    /// Kind 1: `(node kind, condition field, body field)` — a guard.
    pub guards: Vec<(String, String, String)>,
    /// Kind 1 way (u): a call-shaped statement may be a macro that
    /// jumps, so a run is read only right after a jump statement.
    pub jump_before_run: bool,
    /// Kind 2: a later definition of a name replaces the earlier one.
    pub redefinition: bool,
    /// Kind 4 way (h): `(unit kind, position, word)` — a constructor,
    /// not read when hollow; the word `=class` is the unit's own class's
    /// name (crate::cancel::stub::constructor).
    pub constructors: Vec<(String, Pos, String)>,
    /// Kind 4: the grammar gives an empty unit no `body` field at all
    /// (plan v2.36 step 7): such a unit reads as zero statements, and the
    /// comments directly under it are the ones that explain it.
    pub empty_body_absent: bool,
    /// Kind 2 way (n): the statement lists a definition and its
    /// redefinition are both members of.
    pub lists: Vec<String>,
    /// Kind 2 way (n): the wrapper a decorated definition stands in.
    pub decorators: Vec<String>,
    /// Kind 3: `(node kind, left, right, plus, minus)` — a sum.
    pub additive: Vec<(String, String, String, String, String)>,
    /// Kind 3 way (a): the leaf kinds that are names.
    pub name_leaves: Vec<String>,
    /// Kind 3 way (a): the call node kinds.
    pub call_nodes: Vec<String>,
    /// Kind 3 way (a): operands the language never evaluates.
    pub unevaluated: Vec<String>,
    /// Kind 3: `(statement kind, call kind, function field, member kind,
    /// receiver field, method field)` — a method call statement.
    pub calls: Vec<(String, String, String, String, String, String)>,
    /// Kind 3: `(statement kind, node kind, left, right, plus operator,
    /// minus operator)` — an augmented assignment statement.
    pub augmented: Vec<(String, String, String, String, String, String)>,
    /// Kind 3: `(first method, second method, arguments)`.
    pub inverse: Vec<(String, String, String)>,
}

/// The table of a language the package gives one; None for the rest.
pub fn spec(lang: Lang) -> Option<&'static CancelSpec> {
    crate::tables::get().cancel.get(lang)?.as_ref()
}
