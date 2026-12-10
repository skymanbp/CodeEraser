//! The package's shape (VERSIONING 7.7.0; the keys are the core's
//! CE.Lang reply, one per table family): typed once at read, so every
//! reader's query is a field or a hash lookup — never a walk over JSON.
//! A per-language table is keyed by the language's report name; the
//! language rows are indexed by wire code.

use super::catalogue::DocCatalogue;
use super::leak::{Leak, leaked, owned};
use super::limits::Limits;
use crate::scan::lang::Lang;
use std::collections::HashMap;
use std::path::PathBuf;

/// Names, kinds or tokens, as the field says.
type Names = &'static [&'static str];
/// A head and its words.
type Rows = &'static [(&'static str, &'static [&'static str])];
/// One string.
type Text = &'static str;
/// Bracket characters.
type Chars = &'static [char];
/// Rows whose head is itself a name list.
type Pairs = &'static [(Names, Names)];
/// Each language's call sites.
type CallSites = ByLang<Vec<crate::scan::call_table::CallSite>>;
/// Each language's protected-call wrappers and their argument counts.
type Wrappers = ByLang<Vec<(String, usize)>>;
/// Each language's docstring hosts.
type DocSpecs = ByLang<crate::docdup::spec::DocSpec>;

/// One table per judged language, by report name.
pub struct ByLang<T>(HashMap<String, T>);

impl<T: Leak> Leak for ByLang<T> {
    type Owned = HashMap<String, T::Owned>;
    fn leak(owned: Self::Owned) -> Self {
        ByLang(owned.into_iter().map(|(k, v)| (k, T::leak(v))).collect())
    }
}

impl<T> ByLang<T> {
    /// This language's table, None for one the package does not judge
    /// (the scan-only arm, plain text, the sentinel).
    pub fn get(&self, lang: Lang) -> Option<&T> {
        self.0.get(lang.name())
    }
}

// The tables read whole, already owned: a FlowSpec or SlotSpec is
// owned strings, and the four derive their own Deserialize.
owned!(
    crate::flow::spec::FlowSpec,
    crate::cancel::spec::CancelSpec,
    crate::merge::slot::SlotSpec,
    crate::graph::spec::Specifier,
    crate::scan::spec::NameStyle,
    crate::graph::deadcode::Position
);

leaked! {
    /// One language row (`languages.rows`), in wire-code order.
    LangRow { code: usize, name: Text, exts: Names, scan_only: bool, prose_only: bool,
              judged: bool, document: bool, flow_judged: bool }
    /// The language rows and the two extension tables beside them.
    Languages { rows: &'static [LangRow], machine_txt: Names, mention_whole_run_exts: Names }
    /// The calls that open a site, the protected-call wrappers and R's
    /// formals.
    Calls { calls: CallSites, protected: Wrappers, r_formals: Rows }
    /// The four-class register's kind tables: each language's extra
    /// unit kinds, then the shared ones.
    Fourclass { extra: ByLang<Names>, redeclaring: Names, package_level: Names,
                java_fields: Names, c_variable: Text, ts_lexical: Names, bodied: Names }
    /// GHC's global package table: each package and its modules.
    HsLadder { boot: Rows }
    /// The JDK's exported packages and `java.lang`'s public types.
    JavaLadder { packages: Names, lang: Names }
    /// Node's builtin modules and the ones only `node:` reaches.
    TsLadder { builtins: Names, prefix_only: Names }
    /// A ladder's one name table.
    StdLadder { std: Names }
    /// A ladder's standard-library table.
    StdlibLadder { stdlib: Names }
    /// Rust's toolchain crates.
    RsLadder { builtin: Names }
    /// The ladders' name tables.
    Ladder { hs: HsLadder, java: JavaLadder, ts: TsLadder, go: StdLadder, py: StdlibLadder,
             lua: StdlibLadder, rs: RsLadder }
    /// The walk's two built-in exclude lists.
    Walk { secret_globs: Names, builtin_excludes: Names }
    /// The docdup family's docstring hosts, markers, kind names and
    /// numbers.
    Docdup { doc_spec: DocSpecs, license_markers: Names, skeleton_prefixes: Names,
             allow_marker: Text, kind_names: Names, min_doc_tokens: usize,
             license_head_lines: i64, verbatim_floor: usize, doc_shingle: usize,
             doc_line_cap: usize }
    /// The resolver configuration names and the TypeScript twins.
    Keys { config_names: Names, twin_exts: Rows }
    /// One tool convention: its name and where its file sits.
    Convention { name: Text, position: crate::graph::deadcode::Position }
    /// The entry-file names and directories, the tool conventions, and
    /// the path forms the liveness role and the convention word read
    /// (release 1.10.0, CE.Lang.Common.PathForms): the runner-test
    /// basenames both take, each reader's test directories, the Cargo
    /// rows, the doc entries and the ambient suffixes.
    Flags { entry_names: Names, entry_dirs: Rows, entry_conventions: &'static [Convention],
            runner_tests: Names, test_dirs_role: Names, test_dirs_word: Names,
            cargo_dirs: Names, cargo_files: Names, doc_names: Names, doc_dirs: Rows,
            ambient_suffixes: Names }
    /// The tombstone reading's vocabularies and numbers, and the site
    /// kinds' names by wire code; since 10.1.0 (plan v2.36 step 2) also
    /// the instruction reading's frames, particles, quote pairs, generic
    /// floors and caps; since step 4 (plan v2.36) the avoid frame's
    /// lead words, the negation reach and the prompt's sentence cap; and
    /// (its follow-up) the place words, the list joiners after a clause
    /// break, the pre-verb words and the head nouns of an item phrase.
    Tombstone { negations: Names, keywords: Names, en_prefix: Names, en_suffix: Names,
                zh_prefix: Names, zh_suffix: Names, marks_en: Names, marks_zh: Names,
                stop_en: Names, min_ascii_name: usize, min_wide_name: usize,
                join_max: usize, open: Chars, close: Chars, kind_names: Names,
                remove_en: Names, remove_zh: Names, avoid_neg_en: Names, avoid_verb_en: Names,
                avoid_neg_zh: Names, avoid_verb_zh: Names, keep_verb_en: Names,
                keep_verb_zh: Names, zh_lead: Names, zh_tail: Names, quote_open: Chars,
                quote_close: Chars, min_generic_words: usize, min_generic_wide: usize,
                instruct_char_cap: usize, instruct_name_cap: usize, zh_object: Names,
                zh_join: Names, clause: Chars, instruct_live_prompts: usize,
                instruct_bind_shapes: usize, avoid_lead_en: Names, avoid_lead_zh: Names,
                avoid_coord_en: Names, avoid_coord_zh: Names, neg_reach: usize,
                instruct_prompt_sentences: usize, place_en: Names, zh_place: Names,
                zh_locative: Names, list_join_en: Names, zh_pre_verb: Names,
                head_noun_en: Names, zh_head_noun: Names }
    /// The compilation database's flag tables.
    Compdb { gnu: Names, skip: Names }
    /// The protocol names a loader, a framework or a platform calls.
    Protocol { py_names: Names, py_prefixes: Names, ts_by_stem: Pairs, ts_pages: Names,
               ts_routes: Names, java_names: Names, c_names: Names, c_prefixes: Names,
               lua_names: Names, love_names: Names, r_names: Names }
    /// One flow kind, a `[name, advisory, en, zh]` row: the name `--kind`
    /// and the feeds read, whether the kind is advisory in every
    /// language, and its display label in each language (plan v2.32
    /// step 5, R8: the GUI's hub reads the labels here).
    KindRow { name: Text, advisory: bool, en: Text, zh: Text }
    /// The flow document's catalogue entry: the kinds by code.
    DocFlow { kinds: &'static [KindRow] }
    /// The check document's catalogue entry (7.9.0): the fail-condition
    /// names and the degraded reasons by code — a face sends the codes.
    DocCheck { failed: Names, reasons: Names }
    /// A degrading family's catalogue entry (7.9.0): its reasons by code.
    DocReasons { reasons: Names }
    /// The scan document's catalogue entry: its held conditions in the
    /// core's canonical order (CE.Scan `conditionNames`) — a condition
    /// is sent by its place here, and the judgment's names are ordered
    /// by it.
    DocScan { conditions: Names }
    /// The erase document's catalogue entry: its class and reason names
    /// by their frozen codes (CE.Erase.Cost) — the trail writer names a
    /// class by them and the trail reader codes one back (release 1.10.0:
    /// the measuring side's copies of the two tables went).
    DocErase { classes: Names, reasons: Names }
    /// The entries this side reads of the report documents' catalogue
    /// (7.8.0): the schema ids and empty documents are the core's
    /// statement and never bound here.
    DocEntries { flow: DocFlow, check: DocCheck, join: DocReasons, deadcode: DocReasons,
                 merge: DocReasons, erase: DocErase, scan: DocScan }
    /// The index's storage tables (7.9.0): the site kinds by their
    /// frozen storage code.
    Store { site_kinds: Names }
    /// The walk's config basenames whose text a resolve/1 request
    /// carries (9.0.0): the core's rule, read here.
    Resolve { configs: Names }
    /// The tombstone class's factory row (plan v2.36 step 7,
    /// CE.Cancel.Factory): its tier and budget when nothing is
    /// declared, and the tier an instruction-only site speaks at most.
    TombstoneFactory { tier: Text, budget: u32, instructed_cap: Text }
    /// The cancel class's factory rows: the class budget, and every
    /// judged kind in code order as `[name, tier]` - the only copy of
    /// the kinds' names this side reads (`off` = not measured).
    CancelFactory { budget: u32, kinds: &'static [(Text, Text)] }
    /// The residue classes' factory values.
    Factory { tombstone: TombstoneFactory, cancel: CancelFactory }
    /// Every table, as the core answers them less the envelope.
    Tables {
        languages: Languages,
        scan: ByLang<crate::scan::spec::LangSpec>,
        flow: ByLang<Option<crate::flow::spec::FlowSpec>>,
        cancel: ByLang<Option<crate::cancel::spec::CancelSpec>>,
        slot: ByLang<Option<crate::merge::slot::SlotSpec>>,
        sites: ByLang<Vec<crate::graph::spec::SiteKind>>,
        calls: Calls, fourclass: Fourclass, ladder: Ladder, walk: Walk, outputs: Rows,
        docdup: Docdup, keys: Keys, flags: Flags, tombstone: Tombstone, compdb: Compdb,
        protocol: Protocol, document: DocCatalogue, store: Store, resolve: Resolve, limits: Limits,
        factory: Factory,
    }
}

impl Languages {
    /// The rows one column picks, as a bitmask at their wire codes —
    /// the judged set (`judged`) and the flow family's (`flow_judged`).
    pub fn mask(&self, pick: impl Fn(&LangRow) -> bool) -> i64 {
        self.rows
            .iter()
            .filter(|row| pick(row))
            .fold(0, |m, row| m | (1 << row.code))
    }
}

/// Every table, read, with where it came from.
pub struct Pack {
    /// The core's digest of the package (its `digest`, its hello's
    /// `tablesDigest`).
    pub digest: u64,
    /// The cache file this package was read from or written to.
    pub source: PathBuf,
    /// Extension to wire code, built at read.
    by_ext: HashMap<&'static str, usize>,
    tables: Tables,
}

impl std::ops::Deref for Pack {
    type Target = Tables;
    fn deref(&self) -> &Tables {
        &self.tables
    }
}

impl Pack {
    /// Read the package text; Err = serde's own words (a missing key is
    /// "missing field `x`"), or language rows out of wire-code order.
    pub(super) fn read(text: &str, digest: u64, source: PathBuf) -> Result<Pack, String> {
        let owned: <Tables as Leak>::Owned =
            serde_json::from_str(text).map_err(|e| e.to_string())?;
        let tables = Tables::leak(owned);
        let rows = tables.languages.rows;
        if let Some((i, row)) = rows.iter().enumerate().find(|(i, row)| row.code != *i) {
            return Err(format!("languages row {i} carries code {}", row.code));
        }
        if rows.len() != Lang::ALL.len() {
            return Err(format!(
                "{} language rows for {} codes",
                rows.len(),
                Lang::ALL.len()
            ));
        }
        let by_ext = rows
            .iter()
            .flat_map(|row| row.exts.iter().map(move |&e| (e, row.code)))
            .collect();
        Ok(Pack {
            digest,
            source,
            by_ext,
            tables,
        })
    }

    /// The wire code an extension belongs to.
    pub fn ext_code(&self, ext: &str) -> Option<usize> {
        self.by_ext.get(ext).copied()
    }
}
