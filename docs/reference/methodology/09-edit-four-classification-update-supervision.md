# Edit four-classification (update supervision)

[index](../methodology.md) · [← 08 Split-ROI seam pricing (four legs)](08-split-roi-seam-pricing-four-legs.md) · [→ 10 Score trajectory — the trend slope verdict](10-score-trajectory-the-trend-slope-verdict.md)

Every edit CodeEraser supervises is reduced to four integer counts per file pair: **matched** (unchanged — never enumerated, it is the diff's complement), **novel** (added, no provenance), **moved** (added or removed with provenance on the other side), **deleted** (removed, no destination). The split is `FourClass { added_novel, added_moved, removed_deleted, removed_moved }` ([model.rs:14-19](../../../cli/src/fourclass/model.rs#L14)) — matched lines are exactly the lines the diff did not report, so the four-class ledger is closed by construction over the changed set.

The design intent is recorded in plan §4.3 ([DEVELOPMENT_PLAN.md:107](../../DEVELOPMENT_PLAN.md#L107)): a difftastic-inspired but self-implemented **integer** cost model, from which a cross-file evidence floor of ≥2 lines is *derived* rather than tuned, plus a decided anchor requirement of one ≥19-alnum evidence line ([DEVELOPMENT_PLAN.md:109-112](../../DEVELOPMENT_PLAN.md#L109)).

### Language split

Judgment (which lines correspond) is Haskell — since plan v2.33 W3 the within-pair move rule, unit attribution, the relocation summary, the one-sided declarations, the duplicated spans and the leftover runs too (`moves/1`, [Moves.hs:5-10](../../../core/app/CE/FourClass/Moves.hs#L5)); the text, the line diff and the unit segmentation are Rust. Nothing text-shaped crosses the wire — only pair indices, line numbers, hashes, and widths ([Wire.hs:9-10](../../../core/app/CE/FourClass/Wire.hs#L9)).

### L1: within-file classification

The measuring side hashes each line with `DefaultHasher` ([model.rs:93-103](../../../cli/src/fourclass/model.rs#L93)), runs a self-contained Myers line diff ([moves.rs:67-76](../../../cli/src/fourclass/moves.rs#L67)), and sends each side's lines as `[content code, fnv1a(trim), alnum width]` with the changed indices and the side's units ([moves.rs:91-120](../../../cli/src/fourclass/moves.rs#L91)). The core classifies each changed line by content lookup against the opposite side:

```
removed line i is MOVED  iff significant(a[i]) && code(a[i]) ∈ added_sig
added   line j is MOVED  iff significant(b[j]) && code(b[j]) ∈ removed_sig
otherwise removed → deleted, added → novel
```

([Classify.hs:56-74](../../../core/app/CE/FourClass/Moves/Classify.hs#L56); the opposite-side sets are built over the content codes of the changed significant lines at [Classify.hs:69-71](../../../core/app/CE/FourClass/Moves/Classify.hs#L69)). A content code ranks the distinct trimmed texts of the request, so equal code is exactly equal trimmed text ([moves.rs:100-106](../../../cli/src/fourclass/moves.rs#L100)).

Two properties are load-bearing:

- **Whitespace-insensitive matching.** Comparison is on the trimmed text, matching git's `--color-moved-ws=allow-indentation-change` ([mod.rs:5-8](../../../cli/src/fourclass/mod.rs#L5)).
- **Significance.** `significant(line) = line.chars().any(char::is_alphanumeric)` ([model.rs:105-112](../../../cli/src/fourclass/model.rs#L105)); the core reads it as an alnum width above zero ([Classify.hs:50-51](../../../core/app/CE/FourClass/Moves/Classify.hs#L50)), the same predicate because trimming removes only whitespace. Blank and pure-punctuation lines carry no move identity and can never be classified moved — they land in novel/deleted. This is the ground-truth convention (labels-v1), and the same function is the single source for eval tooling.

Sides are marked independently, so `added_moved` and `removed_moved` need not balance ([mod.rs:8-10](../../../cli/src/fourclass/mod.rs#L8)).

Each moved line is attributed to the innermost unit containing it — `owner` picks the minimum-span unit, the first of equal spans — the core's L1 answer as a unit index ([Classify.hs:80-88](../../../core/app/CE/FourClass/Moves/Classify.hs#L80)), and the measuring side's own `owner` ([units.rs:253-258](../../../cli/src/fourclass/units.rs#L253)) for the cross-pair blocks it attributes. Unit keys are `name/arity` for code ([units.rs:35-37](../../../cli/src/fourclass/units.rs#L35)), heading text for Markdown — ATX or setext, the ladder's own heading walk ([units.rs:180-199](../../../cli/src/fourclass/units.rs#L180)), and `#id` for an HTML element carrying an `id`, nested where the elements nest ([units.rs:201-226](../../../cli/src/fourclass/units.rs#L201)). Non-function named units (Rust `const_item`, `static_item`, `struct_item`, `enum_item`, `trait_item`, `mod_item`; Python `class_definition`; TS/TSX class/interface/enum declarations and, since plan v2.30 step 5b-6, module-level `lexical_declaration` / `variable_declaration`; since plan v2.17 L round step 8 Go `type_spec`/`type_alias`, joined by package-level `const_spec`/`var_spec`, and Haskell `data_type`/`newtype`/`type_synomym`/`class`/`type_family`/`data_family`; since plan v2.30 C and C++'s macros (`preproc_def`, `preproc_function_def`), bodied struct / union / enum specifiers, `type_definition` and file-scope variable `declaration`s, plus C++'s `class_specifier`, `namespace_definition` and `alias_declaration`; Java's five type declarations plus `static` `field_declaration` and interface `constant_declaration`; Lua and R none — the register is the symbols domain too, so a named type form must be a unit to carry a visibility word, and which names each form binds is `declared.rs`'s one question) are registered only for relocation reporting, not for the M1 function metrics (the core's lists since plan v2.32 step 2 — C's at [C.hs:13-17](../../../core/app/CE/Lang/C.hs#L13), the shared ones at [Graph.hs:25-60](../../../core/app/CE/Lang/Common/Graph.hs#L25), read by [kinds.rs:30-33](../../../cli/src/fourclass/kinds.rs#L30) — [declared.rs:1-32](../../../cli/src/fourclass/declared.rs#L1)). Rust `impl_item` gets an impl key `impl Foo` / `impl Advisor for Foo` ([units.rs:158-171](../../../cli/src/fourclass/units.rs#L158)) so that methods of different impls are not seen as top-level.

A unit is reported **relocated intact** when it exists on both sides and *every* changed line inside either span is a move: `rm + ad > 0 && moved_of(true, key) == rm && moved_of(false, key) == ad`, each before unit against the first after unit of its key ([Classify.hs:90-109](../../../core/app/CE/FourClass/Moves/Classify.hs#L90)).

**Diff degradation.** The Myers search is bounded by `MAX_D = 3000` ([diff.rs:20](../../../cli/src/fourclass/diff.rs#L20)); beyond it the trimmed window is reported wholesale changed, which over-counts novel/deleted but never invents a move, and sets `degraded` ([diff.rs:38-45](../../../cli/src/fourclass/diff.rs#L38)). The one-side-empty case (pure creation/deletion) bypasses the bound entirely because its minimal script is exact by construction ([diff.rs:36-40](../../../cli/src/fourclass/diff.rs#L36)).

### The integer cost model

All of it is four constants ([Cost.hs:1-6](../../../core/app/CE/FourClass/Cost.hs#L1) — integers because floats tie-break differently across platforms and the output contract is byte determinism):

| constant | value | source |
|---|---|---|
| `movedCost` (m) — explain a line as moved | `1` | [Cost.hs:22](../../../core/app/CE/FourClass/Cost.hs#L22) |
| `plainCost` (v) — leave a line novel/deleted | `3` | [Cost.hs:26](../../../core/app/CE/FourClass/Cost.hs#L26) |
| `siteCostWithin` — open a relocation site inside one pair | `0` | [Cost.hs:31](../../../core/app/CE/FourClass/Cost.hs#L31) |
| `siteCostCross` — open a site across two pairs | `2` | [Cost.hs:38](../../../core/app/CE/FourClass/Cost.hs#L38) |

A site opens iff explaining its lines as moved strictly beats leaving them plain:

```
siteOpens s n  =  n * movedCost + s  <  n * plainCost
```

([Cost.hs:47-50](../../../core/app/CE/FourClass/Cost.hs#L47)). Ties resolve to *not* opening. The arithmetic rides `Integer`, not machine `Int` ([Cost.hs:49-50](../../../core/app/CE/FourClass/Cost.hs#L49)).

Two consequences, both theorems rather than thresholds:

- `siteCostWithin = 0` ⇒ `1*1 + 0 < 1*3`, so **any single matching line opens a within-file site** — which is exactly L1's unfloored rule ([Cost.hs:28-29](../../../core/app/CE/FourClass/Cost.hs#L28)).
- `siteCostCross = 2` ⇒ a single cross line gives `1*1 + 2 = 3 = 1*3`, a tie, which does not open. So `destFloor`, defined as the least `n` with `siteOpens siteCostCross n` ([Cost.hs:53-56](../../../core/app/CE/FourClass/Cost.hs#L53)), evaluates to **2**. That tie *is* the coincidence rejection ([Cost.hs:33-36](../../../core/app/CE/FourClass/Cost.hs#L33)).

The sensitivity test pins the knob as live: `destFloor == 2` and `not (siteOpens 2 1)` ([SpecProbes.hs:62-63](../../../core/test/SpecProbes.hs#L62)), and perturbing the site cost moves the floor — `s ∈ {0,2,4,6}` ⇒ floor `{1,2,3,4}` ([SpecProbes.hs:64-67](../../../core/test/SpecProbes.hs#L64)).

### Line-evidence floor plus the anchor-line requirement

`destFloor` alone is insufficient in two measured ways, so acceptance of a cross-pair block requires **three** conditions ([Anchor.hs:117-136](../../../core/app/CE/FourClass/Anchor.hs#L117)):

1. **Block start.** `isStart` — position 0 on either side, or unequal predecessor hashes ([Anchor.hs:129-132](../../../core/app/CE/FourClass/Anchor.hs#L129)). Each maximal block is therefore discovered exactly once; interior positions fail the test. Block length `n` is the common prefix of the two tails ([Anchor.hs:133](../../../core/app/CE/FourClass/Anchor.hs#L133)).
2. **Distinct-content floor.** `distinctEvidence = |{ hash(line) : line ∈ evidence }| >= destFloor` ([Anchor.hs:120](../../../core/app/CE/FourClass/Anchor.hs#L120), [Anchor.hs:135](../../../core/app/CE/FourClass/Anchor.hs#L135)). Counting *distinct content values*, not lines: one common line repeated twice is a single piece of evidence, and length alone let `[x,x]` matched against `[x,x]` clear the floor ([Anchor.hs:109-112](../../../core/app/CE/FourClass/Anchor.hs#L109)).
3. **Anchor line.** `anchored = any (\(_,_,w) -> w >= anchorFloor) evidence` with `anchorFloor = 19` ([Anchor.hs:136](../../../core/app/CE/FourClass/Anchor.hs#L136), [Cost.hs:66-67](../../../core/app/CE/FourClass/Cost.hs#L66)). `w` is the line's **alnum width**: alphanumeric characters of the trimmed content, measured by the Rust aligner and shipped as a line fact ([model.rs:114-120](../../../cli/src/fourclass/model.rs#L114), [Wire.hs:42-45](../../../core/app/CE/FourClass/Wire.hs#L42)).

`anchorFloor` is the one constant that is **decided, not derived**. Its recorded basis ([Cost.hs:59-65](../../../core/app/CE/FourClass/Cost.hs#L59)): in the dual-corpus shadow ablation the invented station's widest anchor measured 16 and the thinnest real anchor 19, so every threshold in 17..19 kills all measured coincidences while keeping every measured real site; 19 is the top of that window. The aggregate form was rejected — `7+16=23` would re-admit the invention. The failing shape it exists to reject: two short distinct lines (`Timeout,` + `TooManyRedirects,`) cleared the old floor on a pure-reformat commit and invented a station ([Anchor.hs:113-116](../../../core/app/CE/FourClass/Anchor.hs#L113)).

**Run structure** is part of the core's L1 answer since plan v2.33 W3 ([Classify.hs:149-168](../../../core/app/CE/FourClass/Moves/Classify.hs#L149); the cross-pair request still carries it as runs, [Wire.hs:39-43](../../../core/app/CE/FourClass/Wire.hs#L39)). Two leftovers are adjacent iff every line between them is also changed and none of those in-between changed lines is significant: an unchanged gap breaks a run, a within-moved line breaks it, blank/punctuation changed lines bridge it ([Classify.hs:158-165](../../../core/app/CE/FourClass/Moves/Classify.hs#L158)). Bridging is bounded by `maxBridge = 7` ([Cost.hs:17-25](../../../core/app/CE/FourClass/Moves/Cost.hs#L17)) — unbounded bridging let two significant lines 1000 punctuation lines apart compress into adjacency. The bound is the maximum observed on the frozen slice; the bridge-width histogram over every leftover run of all 47 commits is `{0:7037, 1:663, 2:411, 3:90, 4:19, 5:17, 6:2, 7:1}` ([Cost.hs:20-23](../../../core/app/CE/FourClass/Moves/Cost.hs#L20)).

**Work budget.** A hash whose removed × added occurrence product exceeds `bucketCap^2` with `bucketCap = 64` is not enumerated, and the reply names `reason: bucket_cap` beside what the other hashes gave; the all-or-nothing is the measuring side's, which reads the reason before anything else and drops the whole reply (the table below) ([Anchor.hs:43-44](../../../core/app/CE/FourClass/Anchor.hs#L43), [Anchor.hs:86-95](../../../core/app/CE/FourClass/Anchor.hs#L86)). The product is computed in `Integer` because machine `Int` is 32-bit on some GHC targets, where two ~50k-occurrence sides would overflow and bypass the budget ([Anchor.hs:82-85](../../../core/app/CE/FourClass/Anchor.hs#L82)). Recorded headroom: largest measured self-slice bucket 9 ([Anchor.hs:42](../../../core/app/CE/FourClass/Anchor.hs#L42)).

**Determinism** is structural, not enforced: no exclusivity, no greedy claiming, no tie-break, because de-duplication commits are many-to-one and accepted blocks are a union of independently derived sets with no dependence on iteration order ([Anchor.hs:6-11](../../../core/app/CE/FourClass/Anchor.hs#L6)). Blocks are sorted on `(bFromPair, bFromLines, bToPair, bToLines)` before emission ([Provenance.hs:38-39](../../../core/app/CE/FourClass/Provenance.hs#L38)).

### Asymmetric extension: phases 2 and 3

Both phases follow from the cost model: adding a line to an already-open site costs `movedCost < plainCost` with no new site cost, so it is always profitable ([Provenance.hs:2-4](../../../core/app/CE/FourClass/Provenance.hs#L2)).

- **Phase 2 (addition side, run-scoped).** An unclaimed added line is marked moved-in iff it sits in a contiguous added run that already contains an anchored line, *and* its hash occurs among the leftover removals of a pair with an established block edge into this pair ([Provenance.hs:59-88](../../../core/app/CE/FourClass/Provenance.hs#L59)). This recovers one-line tails of proven relocations without licensing file-wide claims.
- **Phase 3 (removal side, asymmetric).** A leftover removed line whose content landed at any marked-in line of a *different* pair is moved-out ([Provenance.hs:96-104](../../../core/app/CE/FourClass/Provenance.hs#L96)) — no run scoping, no site membership required.

The asymmetry is the product thesis, stated at [Provenance.hs:5-11](../../../core/app/CE/FourClass/Provenance.hs#L5): on the removal side, "the content left its home" is itself provenance (bulk removal of copies is the normal shape of a de-duplication refactor); on the addition side, a fresh line duplicating removed content is **duplication** — the signal the product exists to catch — so additions require site or edge evidence.

Only anchored block lines appear in `blocks`; lines admitted by extension or source attribution appear in `moved` but not in `blocks` — they are a relocation's tail, not its evidence ([Wire.hs:74-77](../../../core/app/CE/FourClass/Wire.hs#L74)).

### Declaration-level relocation (proto 7.1.0)

The core's L1 answer names the units whose (key, kind) occurs exactly once on one side of a file pair and not on the other ([Classify.hs:111-121](../../../core/app/CE/FourClass/Moves/Classify.hs#L111)); the measuring side maps them back to keys and sends paired optional `declRem` / `declAdd` rows `[fnv1a(key), kind, start, end]`; names remain local ([decls.rs:35-47](../../../cli/src/fourclass/decls.rs#L35)). The existing capability stays `fourclass/2`.

Haskell accepts `p → q` for a vanished key of the same kind appearing in exactly one other pair, when the leftover content inside the two declaration spans shares at least `declFloor` distinct hashes ([Decl.hs:71](../../../core/app/CE/FourClass/Decl.hs#L71)). Multiple sources may feed that destination; two destinations refuse the key. Every measured pair is sent, including pairs without leftover lines, because they may contain a competing destination.

The declaration key supplies provenance identity and pays the cross-site cost: `declCredit = siteCostCross`. Thus `declFloor = least n with siteOpens (siteCostCross - declCredit) n = 1` ([Cost.hs:77](../../../core/app/CE/FourClass/Cost.hs#L77), [Cost.hs:87-90](../../../core/app/CE/FourClass/Cost.hs#L87)). One shared line opens an edge; zero does not. Setting the credit to zero restores `destFloor = 2`.

The key replaces the line anchor for this stage. The four identical body lines of `CLASSES` have a widest alphanumeric width of 14, below `anchorFloor = 19`; they can identify content once the declaration identifies its destination. The known requests reformat coincidence has no vanished declaration and gains no declaration edge.

The stage only appends relocations with `lines = 0`; line classifications, blocks, suspicions and scores do not change. A line relocation that already names either end wins, so the same edge is reported once ([edges.rs:40](../../../cli/src/fourclass/batch/edges.rs#L40)). The frozen L2 documents and their seven line gates remain unchanged.

Boundary: tables must arrive together and cover every pair ([Decl.hs:49](../../../core/app/CE/FourClass/Decl.hs#L49)). Absent tables mean unmeasured; empty tables mean measured with no candidates. Above `declCap = 65536` declaration rows across both tables, the core refuses the entire table with `unitEdges: []` and `unitEdgesDropped: true` ([Decl.hs:27](../../../core/app/CE/FourClass/Decl.hs#L27)). Older replies without `unitEdges` and over-cap replies add no declaration rows.

The [measured continuation ledger](../../EVAL-SET-M5-3.md#声明级搬迁o48) records each of the six previously uncovered pairs. The adapted `~out_dir` retains its key but no identical significant content; name/kind plus content, T2 equality and structural-skeleton equality do not identify it. A similarity rule would need its own definition and evaluation.

### Stacking suspicion

One M4 judgment rule ships, intent-free by design ([Verdict.hs:1-14](../../../core/app/CE/FourClass/Verdict.hs#L1)). It fires only on a conjunction of three signals, two of them one line since proto 7.0.0 ([Verdict.hs:42-48](../../../core/app/CE/FourClass/Verdict.hs#L42)):

```
inDup   >= stackingNovelFloor          -- ≥ 20 novel lines INSIDE a newly duplicated unit's span
&& deleted * stackingRatio < novel     -- deletions under novel/10
```

with `stackingNovelFloor = 20` ([Verdict.hs:25-26](../../../core/app/CE/FourClass/Verdict.hs#L25)) and `stackingRatio = 10` ([Verdict.hs:30-31](../../../core/app/CE/FourClass/Verdict.hs#L30)). Rationale as recorded: below the floor even a true duplicate is a nit; editing-in-place removes roughly what it adds, while stacking removes almost nothing ([Verdict.hs:23-31](../../../core/app/CE/FourClass/Verdict.hs#L23)). `inDup` is the count of the pair's novel lines that fall inside any shipped span ([Verdict.hs:46](../../../core/app/CE/FourClass/Verdict.hs#L46)): a fresh copy written beside the old one puts its lines there, while twenty novel lines elsewhere in a file that happens to gain a duplicate key are ordinary editing — the 6.x rule joined the two signals and fired on that shape (plan v2.29 step 8, O47; [Verdict.hs:34-41](../../../core/app/CE/FourClass/Verdict.hs#L34)). The removal ratio still reads the whole edit.

`novel` and `deleted` here are **post-reclassification** — the novel LINES and the deleted count — supplied by the caller, not the raw leftover list lengths, which would overcount ([Verdict.hs:33-36](../../../core/app/CE/FourClass/Verdict.hs#L33)). They are the sent-leftover lines not present in the phase marks, `leftLines side marks p`, kept as lines on the addition side so the rule can place them and counted on the removal side ([Provenance.hs:30](../../../core/app/CE/FourClass/Provenance.hs#L30), [Provenance.hs:34-35](../../../core/app/CE/FourClass/Provenance.hs#L34)).

**The duplication evidence** (`dupSpans`) is one `[fnv1a(key), start, end]` row per after-side occurrence of a newly duplicated unit key, computed in the core's L1 answer since plan v2.33 W3 over key codes and line numbers only, since symbol knowledge stays on the Rust side per ADR-002 ([Classify.hs:123-138](../../../core/app/CE/FourClass/Moves/Classify.hs#L123), [Wire.hs:50](../../../core/app/CE/FourClass/Wire.hs#L50), [Wire.hs:67](../../../core/app/CE/FourClass/Wire.hs#L67)). A key qualifies iff its after-side count rises to ≥2 *and* strictly exceeds its before-side count ([Classify.hs:133-134](../../../core/app/CE/FourClass/Moves/Classify.hs#L133)); a span with `start < 1` or `end < start` is refused by name at the envelope, pair index named ([FourClass.hs:41-42](../../../core/app/CE/FourClass.hs#L41)). Three scoping exclusions, each a measured false-positive source ([Classify.hs:140-146](../../../core/app/CE/FourClass/Moves/Classify.hs#L140), the stack bit the measuring side sends at [moves.rs:78-82](../../../cli/src/fourclass/moves.rs#L78)):

- **top-level only** — a unit strictly span-contained in another is excluded ([Classify.hs:145](../../../core/app/CE/FourClass/Moves/Classify.hs#L145)), because a method nested in two different classes shares its flat key legitimately;
- **`(anonymous)` keys excluded** — an anonymous closure has no stacking identity;
- **`impl ` keys excluded** — impl blocks are containers so methods are not top-level, never stacking identities themselves; a type's inherent and trait impls, or split inherent impls, coexist in normal Rust.

Recorded FPR effect of this scoping on the real-edit corpus: `contracts/eval/fpr-fourclass-v1.json` flagged 8/600 before, 0/600 after ([EVAL-SET.md:138](../../EVAL-SET.md#L138)).

The output is `(pair index, "stacking")` ([Verdict.hs:44](../../../core/app/CE/FourClass/Verdict.hs#L44)); the report renders it as `{"file": …, "kind": …}` ([session.rs:136-140](../../../cli/src/fourclass/session.rs#L136)).

The other §4.3 rules — novel-vs-repository similarity as duplicate-implementation suspicion, and MinHash paragraph similarity as restatement suspicion ([DEVELOPMENT_PLAN.md:121-125](../../DEVELOPMENT_PLAN.md#L121)) — are not implemented in this module; `CE.FourClass.Verdict` exports exactly one rule ([Verdict.hs:1-2](../../../core/app/CE/FourClass/Verdict.hs#L1)).

### The L0 / L1 / L2 fallback ladder

Plan §4.3 B3c defines three rungs, each the control group for the next ([DEVELOPMENT_PLAN.md:114-117](../../DEVELOPMENT_PLAN.md#L114)):

| rung | definition | measured on the eval corpus |
|---|---|---|
| **L0** | `git diff --numstat -M -C --find-copies-harder`, zero self-implementation | moved recall **0/62** ([EVAL-SET.md:56](../../EVAL-SET.md#L56)); the `--color-moved=plain` reference reaches 62/62 recall but 62/125 precision, 63 blank-line artifacts ([EVAL-SET.md:57](../../EVAL-SET.md#L57)) |
| **L1** | L0 + function-boundary alignment (tree-sitter symbol table) | moved recall **62/62**, precision **100%**, 195/200 sample-exact ([EVAL-SET.md:66](../../EVAL-SET.md#L66)); on the whole-commit slice, cross-file recall **0/547** — a structural blind spot ([EVAL-SET.md:91-92](../../EVAL-SET.md#L91)) |
| **L2** | cross-file provenance judgment (the integer cost model above); AST units used for attribution and the relocation register, with a declaration stage for units below the line floor | cross-file recall **547/547** (366 out + 181 in), misses = 0; zero false cross-predictions on commits with no cross-move ground truth ([EVAL-SET.md:112](../../EVAL-SET.md#L112)) |

L2 must prove incremental gain over L1 or the ladder falls back to L1 ([DEVELOPMENT_PLAN.md:117](../../DEVELOPMENT_PLAN.md#L117)).

**L1 is the IR producer, not a modified engine.** L2 asks the core for L1 per pair (`moves/1`), ships only the leftovers (significant lines L1 called novel/deleted) as `[line, fnv1a(trim), alnum_width]` grouped into runs, and applies a monotone delta ([batch.rs:1-6](../../../cli/src/fourclass/batch.rs#L1), [batch.rs:155-168](../../../cli/src/fourclass/batch.rs#L155)). Changed pairs are packed into `moves.request` bodies under the core's line and unit ceilings (`movesLineCap = 4194304`, `movesUnitCap = 262144`, [Cost.hs:7-15](../../../core/app/CE/FourClass/Moves/Cost.hs#L7)), and under the protocol's line (`limits.caps.line_bytes`), so only a single pair over a ceiling meets a named answer ([moves.rs:84-90](../../../cli/src/fourclass/moves.rs#L84)).

The delta is monotone in one direction only: `removed_deleted → removed_moved`, `added_novel → added_moved` ([Wire.hs:85-87](../../../core/app/CE/FourClass/Wire.hs#L85), [delta.rs:61-66](../../../cli/src/fourclass/batch/delta.rs#L61)). L2 can therefore only reclassify plain lines as moved, never the reverse.

**Every fallback carries a named reason.** Since plan v2.33 W3 L1 is the core's too, so a failure before L1 answers leaves no pairs; a failure after it returns the core's L1 pairs ([batch.rs:8-12](../../../cli/src/fourclass/batch.rs#L8)):

| condition | pairs | `degraded` reason | `link_failed` |
|---|---|---|---|
| no core link | none | `"no_link"` ([batch.rs:55-57](../../../cli/src/fourclass/batch.rs#L55)); the daemon appends its last core-open error, `no_link: <why>` (v2.35) | false |
| link alive, capability `moves/1` or `fourclass/2` absent | none | `"no_capability"` ([batch.rs:58-60](../../../cli/src/fourclass/batch.rs#L58)) | false |
| one pair whose `moves/1` body alone passes the protocol's line | none | `moves/1: request line … not sent` ([batch.rs:66-67](../../../cli/src/fourclass/batch.rs#L66)) | false |
| error on `moves/1` (the link lost, or the core refused) | none | the error string ([batch.rs:69-70](../../../cli/src/fourclass/batch.rs#L69)) | **true** only when the framing was lost (`Link::is_broken`) |
| L1 reply degraded (e.g. `moves_too_large`) or malformed | none | that reason or the named check ([batch.rs:74-77](../../../cli/src/fourclass/batch.rs#L74)) | false |
| no leftovers to ask about | L1 | `None` — the pass ran vacuously ([batch.rs:78-84](../../../cli/src/fourclass/batch.rs#L78)) | false |
| error on the cross-pair request (the link lost, or the core refused) | L1 | the error string ([batch.rs:86](../../../cli/src/fourclass/batch.rs#L86)) | **true** only when the framing was lost (`Link::is_broken`) |
| core answered with a `reason` (e.g. `bucket_cap`) | L1 | that reason ([batch.rs:113-117](../../../cli/src/fourclass/batch.rs#L113)) | false |
| core answered, delta failed validation | L1 | the merge error ([batch.rs:87-89](../../../cli/src/fourclass/batch.rs#L87)) | false |

`link_failed` is stated rather than inferred because the restart budget keys on it ([batch.rs:51](../../../cli/src/fourclass/batch.rs#L51)). A degraded reply may carry partial blocks; the reason is checked **before** merge on purpose, since applying them would be partial L2 behind a flag ([batch.rs:113-117](../../../cli/src/fourclass/batch.rs#L113)). Capability `fourclass/2` is the anchor-width request shape (proto 2.0.0); a client probing `fourclass/1` sees absence and degrades to L1 loudly rather than sending the un-parseable two-element shape ([VERSIONING.md:515-516](../../../contracts/VERSIONING.md#L515)).

### Boundary checks

The reply is an answer, not an authority ([delta.rs:4-5](../../../cli/src/fourclass/batch/delta.rs#L4)):

- **Merge is all-or-nothing.** `merge` works on a copy; an in-place form leaked a half-merged result through the error path as the claimed "pure L1 fallback" ([delta.rs:18-20](../../../cli/src/fourclass/batch/delta.rs#L18), [batch.rs:118-120](../../../cli/src/fourclass/batch.rs#L118)).
- **Each returned line is consumed once** from a per-side unconsumed set; a double-listed line is a named error, not a `usize` underflow that produced ~18e18 "deleted" lines ([delta.rs:13-16](../../../cli/src/fourclass/batch/delta.rs#L13), [delta.rs:58-59](../../../cli/src/fourclass/batch/delta.rs#L58)).
- **Wire indices are bounds-checked**, not used as slice subscripts, in both the merge and the report — the report path runs inside the daemon, which has no `catch_unwind` ([delta.rs:100-102](../../../cli/src/fourclass/batch/delta.rs#L100), [session.rs:114-124](../../../cli/src/fourclass/session.rs#L114)).
- **The core checks pair uniqueness and within-first**, alongside declaration and duplication-span validation, at its boundary ([FourClass.hs:35-48](../../../core/app/CE/FourClass.hs#L35)): no duplicate pair index (Anchor's run maps key on `(pair, run)`, so `M.fromList` would silently drop an earlier duplicate's runs), and **within-first** — no leftover added hash of a pair may occur among that same pair's leftover removed hashes. Within-first is L1's within-file consumption rule seen from the judgment side; verifying its consequence turns a cross-language assumption into a checked contract ([FourClass.hs:3-6](../../../core/app/CE/FourClass.hs#L3)).
- **Blocks are unit-attributed line by line**, not head-line only: one block can span several units, and head-line attribution left 7 of 35 registered units unnamed ([delta.rs:89-94](../../../cli/src/fourclass/batch/delta.rs#L89)).

### Session scope

The session's file pairs come from `git diff --name-status -z -M -C HEAD` ([session.rs:24-26](../../../cli/src/fourclass/session.rs#L24)). A copy record (`C`) carries two paths and maps to an **added** file — the source survives and the destination is new material, which is precisely the duplication signal ([session.rs:84-87](../../../cli/src/fourclass/session.rs#L84)); consuming only one of its two tokens desynchronizes the whole stream. Pairs are filtered by `Lang::judged_path` — the scan-only arm is size-gated and never four-classified ([session.rs:94-98](../../../cli/src/fourclass/session.rs#L94)).

Cross-file relocations remain **informational by default** ([session.rs:3-8](../../../cli/src/fourclass/session.rs#L3)): claiming a move where there is duplication would hide duplication inside a health signal, so no tier reads this report. What changed at plan v2.29 step 10 is that the class now has the changeset-level ledger R-L2-4 asked for — [FPR-L2.md](../../FPR-L2.md), the same three frozen corpora the L2 bar and the invention gate use, replayed commit by commit through the audit's own judgment path (`Judge::judge_changeset`, the seam `classify` itself calls). The deny predicate it measures is the counterfactual `[guard] mode == "deny"` **and** a non-empty `suspicions` — the M4 stacking conjunction alone; relocations ride the ledger as evidence and never as a conviction, because a clean refactor produces them by the hundred. **No default tier moved**: the ledger is the evidence a promotion would be argued from, and the frozen contract's `promoted` field says `false`. First measurement: 821 complete changesets, zero skips, zero intercepts — strict 0/125, wide 0/820 — while the one copy positive, ripgrep `1035f6b1`, was missed (recall 0/1); zero false positives must not be read as a general ability to recognize relocation or copying.

### Constants not found

Plan §4.3 lists three suspicion rules ([DEVELOPMENT_PLAN.md:121-125](../../DEVELOPMENT_PLAN.md#L121)); only the stacking rule is a four-class verdict, and the other two were built in the families whose evidence they are, not here (plan v2.30 step 5b ruling). The duplicate-implementation rule is the write-time duplicate class: the daemon's T1/T2 fingerprint probe over the content about to be written, minus the matches the replaced content already carried, so its "similarity threshold" is the clone family's own block admission and no constant of it is declared twice. The subtraction counts copies (release 1.10.0; `subtract`, [probe.rs:133](../../../cli/src/guard/probe.rs#L133)): the probe reports, per source region, how many disjoint copies the probed text holds; a match stands for that many units; `cover(l)` is the sum of the replaced text's copies over source line `l`, and walking the new text's matches in probe order, a unit is carried iff some line of its region still has `used(l) < cover(l)` (and then uses one on every line), any other unit is novel, and a match with one novel unit is denied. Three properties follow and are pinned by the unit legs: (P1) with one copy everywhere and at most one new match per replaced one on each line it is the older "any overlap carries" rule, so a copy the probe split in two after an insertion inside it is still carried; (P2) n identical copies over a replaced text that held k of them are carried iff n ≤ k; (P3) a second copy whose run ends elsewhere on the same source lines is a second match, finds every line used up, and is novel. A match whose region or count is unanswered is novel on the new side and gives no cover on the replaced side. The restatement rule is the docdup family: MinHash/LSH candidates over shingled paragraphs, re-checked by exact Jaccard against `jaccardNum = 80` / `jaccardDen = 100` ([Docdup/Cost.hs:30-31](../../../core/app/CE/Docdup/Cost.hs#L30), [Docdup/Cost.hs:33-34](../../../core/app/CE/Docdup/Cost.hs#L33)), read by `ce docdup` and by `ce check` as kind `2` sim rows — a report and a score leg, not a hook. No constant of either rule lives in `core/app/CE/FourClass/` or `cli/src/fourclass/`, and none is owed.
