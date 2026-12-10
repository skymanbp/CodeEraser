# Methodology

CodeEraser applies deterministic computation to the non-deterministic
output of language models. A model writing into a long-lived repository
drifts toward stacking rather than editing — the same function
implemented twice, the same fact restated in a third file, an update
that arrives as an append, a file that only ever grows — and the
temptation is to audit that drift with a second model. This document
records the opposite commitment: every verdict CodeEraser issues is a
computation over facts extracted from the tree — token fingerprints,
tree edit distances, graph in-degrees, git-window counts, integer and
rational arithmetic against thresholds that are written down — and it is
reproducible byte for byte on the same tree, on any machine, at any
hour, with no sampling temperature anywhere between the evidence and the
verdict. Nothing here asks a model what it thinks of your code. A
disagreement about code health is settled by re-running the number and
reading the `file:line` it points at, not by a second opinion; that is
why the judgment layer is a pure function of measured facts and why the
size hard line is a declared line — 750 by default, or the `file_lines_fail` a `[[rules.class]]` declares for the paths it owns — while the soft line is a
statistic of the repository's own frozen distribution
([DEVELOPMENT_PLAN.md:61](../DEVELOPMENT_PLAN.md#L61),
[size-advisory.md:37-40](size-advisory.md#L37)).

## How to read this

Every section below is split the same way, along ADR-002
([DEVELOPMENT_PLAN.md:170-175](../DEVELOPMENT_PLAN.md#L170)): the
**measurement** side is Rust — tree-sitter parsing, symbol and span
extraction, the winnowing index, git history extraction — and emits a
normalized IR; the **judgment** side is Haskell (`ce-core`) — the rule
engine, the four-classification, TSED, graph analysis, scoring and the
ratchet — and turns those facts into verdicts
([DEVELOPMENT_PLAN.md:158-161](../DEVELOPMENT_PLAN.md#L158),
[README.md:168](../../README.md#L168)). The boundary has a one-line
test, from ADR-008 as amended in plan v2.33 (2026-10-04): what touches
the world — files, tree-sitter, SQLite, git, processes — stays in Rust;
a computation over facts Rust has read, integers or text, belongs to the
core, and text crosses only the local pipe between `ce` and its child
`ce-core`, with the privacy guarantees unchanged
([DEVELOPMENT_PLAN.md:238](../DEVELOPMENT_PLAN.md#L238)). Each booklet
describes its family's wire as it is today. So read each
section as *facts → predicate → verdict*: the formula and its constants
are the contract, the knobs are echoed back in the report, and each is
cited to the file and line that implements it. No number in this
document is quoted from memory; if a value is not traceable to a source
line, it is not here.

## Contents

One file per judgment family. They are separate files because this
repository's own size gate says so: the assembled booklet ran past the
750-line hard line, and a document that argues for splitting long files
does not get an exemption from the rule it argues for.

| # | Section | What it judges |
|---|---|---|
| 1 | [T1/T2 clone detection — winnowing fingerprint index](methodology/01-t1-t2-clone-detection-winnowing-fingerprint.md) | exact and parameterized duplicate blocks |
| 2 | [T3 near-miss clones — Tree Edit Distance (TSED)](methodology/02-t3-near-miss-clones-tree-edit-distance-tsed.md) | structurally similar implementations |
| 3 | [Documentation duplication — shingling + MinHash/LSH](methodology/03-documentation-duplication-shingling-minhash.md) | repeated paragraphs, comments, docstrings, HTML page text and plain text |
| 4 | [Structure judgment — tree-scale entropy, eight axes](methodology/04-structure-judgment-tree-scale-entropy-seven.md) | tree-scale structure, axes S0-S7 |
| 5 | [Scoring and the ADR-006 ratchet](methodology/05-scoring-and-the-adr-006-ratchet.md) | the composite score and the only-tightens baseline |
| 6 | [Graph liveness and dead-code verdicts](methodology/06-graph-liveness-and-dead-code-verdicts.md) | import edges, in-degree, unreferenced files under their roots, the dead-file gate |
| 7 | [The three-signal join](methodology/07-the-three-signal-join.md) | similarity x graph position x history |
| 8 | [Split-ROI seam pricing (four legs)](methodology/08-split-roi-seam-pricing-four-legs.md) | whether a long file is worth splitting |
| 9 | [Edit four-classification (update supervision)](methodology/09-edit-four-classification-update-supervision.md) | matched / novel / moved / deleted |
| 10 | [Score trajectory — the trend slope verdict](methodology/10-score-trajectory-the-trend-slope-verdict.md) | the score trajectory's slope |
| 11 | [FPR discipline and the guard tier ladder](methodology/11-fpr-discipline-and-the-guard-tier-ladder.md) | which rule class may deny, and on what record |
| 12 | [Deterministic erase — the safety predicate](methodology/12-deterministic-erase-the-safety-predicate.md) | what is provably safe to delete |
| 13 | [Unmentioned-declaration advisory — the mention veto](methodology/13-unmentioned-declaration-advisory.md) | declarations no other file spells (advisory, never a verdict) |
| 14 | [Tombstone residue — the erased-name conjunction](methodology/14-tombstone-residue-the-erased-name-conjunction.md) | names a change erased that the same change writes back as an absence |
| 15 | [Same-role advisor — sparse retrieval and in-repo association](methodology/15-same-role-advisor-sparse-retrieval-and-in-repo-association.md) | the units that play the same part as one unit (advisory, never a verdict) |
| 16 | [Code query and architecture rules — Datalog over the index's facts](methodology/16-code-query-and-architecture-rules-datalog-over-the-index.md) | a question over the index's facts answered with its derivations; architecture assertions judged as a gate |
| 17 | [Intra-function dead code — the flow graph, reachability and liveness](methodology/17-intra-function-dead-code-flow-graph-reachability-and-liveness.md) | unreachable statements, dead stores and unread locals inside one function (unread parameters as advice) |
| 18 | [Clone merge suggestions — anti-unification over the clone families' trees](methodology/18-clone-merge-suggestions-anti-unification.md) | how each clone group would fold into one function: its parameters, the member kept, the lines saved, feasible or why not — advice |
| 19 | [Architecture analysis — layers, cuts, clusters, impact](methodology/19-architecture-analysis-layers-cuts-clusters-impact.md) | the directory graph's layers and cheapest cycle cuts, file clusters and misplaced files, a change's impact, per-directory metrics — advice |
| 20 | [Cancel residue — code left in place but disabled](methodology/20-cancel-residue-code-left-in-place-but-disabled.md) | code a change turned off without deleting it — commented out, switched off, overridden, undone, left as a shell |
