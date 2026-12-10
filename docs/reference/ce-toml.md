<!-- GENERATED — do not edit. Regenerate: CE_BLESS=1 cargo test --manifest-path cli/Cargo.toml --test it docs_gate::. CI reddens when this file drifts from its regeneration. Length rides the CLI surface (a machine-generated projection, the hs_boot stance), so the scan's file-lines warn on the CLI page is an accounted standing warn, not maintained prose over budget. -->

# `ce.toml` reference

Declarative-only by design (plan §5.9): no executable fields, ever. An unknown key is a parse error (`deny_unknown_fields`) — the guard then degrades to observe and NAMES the error instead of silently dropping a mistyped policy. An *(absent)* judgment knob means the Haskell core's own default judges; every report echoes its effective values under `knobs`.

## Top level

| key | default | meaning |
|---|---|---|
| `exclude` | *(absent)* | Extra exclude globs, added on top of the built-in defaults (plan §4.1); gitignore syntax, `/` separators only — a `\` (an escape in this syntax, never a separator) and a leading `!` or `#` are refused by name, a literal metacharacter is written as a class (`[*]`), `dir/` names a directory. A committed ratchet row whose file an exclude (or an ignore file) hides is `dropped`, not removed: `ce check` fails by name (`rows_dropped`, 6.4.0) until `CE_ACCEPT_FENCE=1 ce baseline` owns the exclusion |

## [thresholds]

| key | default | meaning |
|---|---|---|
| `file_lines_warn` | `300` | Warn once a source file passes this line count |
| `file_lines_fail` | `750` | Hard file budget: scan fails past it, and the guard refuses a write that grows a file past it (a file already past it may keep or shrink, so it can be split one step at a time) |
| `fn_lines_warn` | `50` | Warn once a function passes this line count |
| `fn_lines_fail` | `75` | Fail once a function passes this line count |
| `params_warn` | `5` | Warn once a function takes more parameters than this |
| `cyclomatic_warn` | `15` | Warn past this cyclomatic complexity |
| `cognitive_warn` | `15` | Warn past this cognitive complexity |
| `cognitive_fail` | `0` | Fail past this cognitive complexity. `0` — the default — is the published "no hard line", so the complexity axis ships with no absolute limit at all: the plan's own §4.1 evidence row records that cognitive complexity has no support on the correctness axis, and a metric this project declines to over-claim gets no wall by default. Declaring one arms `ce scan`'s fail tier (and `[[rules.class]]`) and nothing else — the score's complexity axis still charges against `cognitive_warn` alone, so turning this on never moves a score, and the PreToolUse hook never reads it (its budget legs are line counts; the hook's only parse is the flow class's lowering, which reads no complexity) |
| `nesting_warn` | `4` | Warn past this block-nesting depth |

## [guard]

| key | default | meaning |
|---|---|---|
| `mode` | *(absent)* | Explicit hook tier for the classes `[guard]` owns — the T1/T2 duplicate write and the hard-budget breach: observe / warn / ask / deny; unset = per-class route defaults (deny for those two FPR-promoted classes, observe otherwise). The tombstone class is NOT one of them: a class with a key of its own decides at that key (`[tombstone] tier`). Any other value is a typo, not a tier: it resolves to observe and the SessionStart line, `ce doctor` and the observe feed all name it, so a mistyped mode can never look armed |
| `zone_tiers` | `false` | Arm the graded-zone tier map (plan v2.7): a write landing <25% into (softLine, hard budget] stays observe, 25–75% warns, >75% asks. Default OFF — the measured record is the `zone_tiers` section of docs/FPR-REPLAY.md (one corpus over the 1% line, so the default stays off) and the factory value is held against that ledger by cli/tests/it/fpr_zone_gate.rs; until a repo opts in the zone is feed-only, and the observe feed records the mapped tier when armed |

## [dedup]

| key | default | meaning |
|---|---|---|
| `budget` | *(absent)* | Only-shrink clone-block budget; `ce dedup --check` fails when the repo exceeds it |

## [graph]

| key | default | meaning |
|---|---|---|
| `entry_globs` | *(absent)* | Extra liveness roots for the deadcode judgment, beyond the mechanical entry conventions; the exclude list's dialect (`dir/` selects the directory's files; `src/**/*.ts` and every other pattern read as written) |
| `crate_roots` | *(absent)* | Rust crate roots of a tree whose manifest lives elsewhere (the test-suite submodule is a slice of the `cli` package): root-relative exact paths. A declared root mounts its `mod` children and anchors `crate::` paths like a manifest target, and is one for the deadcode entry role; a declared path that is not a walked Rust file is refused by name |
| `scc_floor` | *(absent)* | The cycle floor: the smallest strongly connected component the graph's cycle table and the score's cycle axis count as a cycle — one knob, two faces (graph/1 `sccFloor`, verdict/1 threshold `cycleFloor`). Absent = 2, a lone file is never a cycle; 1 counts a file exactly when it imports itself; 0 is refused by name |
| `search_roots` | *(absent)* | A table of language name → root-relative directories that language's ladder consults (plan v2.30): `c = ["third_party/include"]` is where a C or C++ `#include "x.h"` looks when the including file's directory holds no `x.h` (two declared roots holding two different files refuse as ambiguous; the compile database answers after them (`compile_commands.json`, `build/compile_commands.json` or `compile_flags.txt`, the three names clangd probes), and for a file no compile chain reaches an `include` directory beside the including file's directory or any ancestor of it is read by convention, undeclared); `java = ["src/main/java"]` settles a class or a package that two walked files or directories answer — one package in two source roots — by the one under a declared directory, where the ladder otherwise refuses as ambiguous; `lua = ["lib"]` joins the directories a `require` searches (the requiring file's own directory, the root, `src`, `lua` and every template the tree's own files write into `package.path`), each tried as `name.lua` then `name/init.lua` (a `vendor` directory would be refused: the walk excludes it by name, so it holds no walked file); `r = ["lib"]` is where a `source("x.R")` looks after the sourcing file's directory and the root; `html = ["site"]` is the deployment root a page's root-relative `/x` resolves under; declared, it replaces the root the page's own URL derives (its canonical, `og:url` or own-language `hreflang` alternate) and the one ancestor directory holding the path, which are read only when nothing is declared (two declared roots holding it refuse as ambiguous). The keys are `c` (C++ shares it), `lua`, `java`, `r`, `html`; any other key is refused at load, and a directory holding no walked file is refused by the walk |

## [score]

| key | default | meaning |
|---|---|---|
| `soft_line_k` | *(absent)* | Relative soft line: the multiplicative-MAD exponent k in S = clamp(median*r^k, [200,500]) (default 2) |
| `rewrite_num` | *(absent)* | Churn axis rewrite-share threshold, ratio numerator (cross-multiplied); ≥ 1 — at 0 every churned entity would read rewrite-heavy, so 0 is refused at load by name |
| `rewrite_den` | *(absent)* | Churn axis rewrite-share threshold, ratio denominator |
| `cochange_floor` | *(absent)* | Co-change count at which a pair counts as entangled; ≥ 1 — at 0 every pair would read hot, so 0 is refused at load by name |
| `viol_cost` | *(absent)* | The score's strictness dial, relative to its neutral value 10 (`violCostNeutral`): score = ⌊scale · (1 − (viol_cost ⁄ 10) · E ⁄ L)⌋, floored at 0, where E is the lines a finding names and L the tree's lines — at 10 the score is the scale times the share of lines no finding names, above 10 harsher (it may reach 0 by choice), below 10 gentler; ≥ 1 — at 0 the score sits at the scale and no floor can fail, so 0 is refused at load by name |
| `default_weight` | *(absent)* | Weight of any axis the weights table does not name (the dead axis excepted: unnamed, it weighs 0) |
| `score_scale` | *(absent)* | The score's full scale (per-mille by default) |
| `weights` | *(absent)* | Per-axis weight numerators by axis name (size / complexity / clone / docdup / deadcode / churn / cycle); an unlisted axis keeps the equal default — except `deadcode`, which weighs 0 unless named (plan v2.35, the dead-file amendment: a class that may not block by default may not pull the score under a floor by default either; `deadcode = 1` turns the axis on as it was before). The weights layer the extent: the heaviest axes' named lines count fully before a lighter axis's join them, and a weight of 0 takes its axis out of the score |
| `tol_num` | *(absent)* | Ratchet ratio leg numerator: a ceiling may grow to ceiling*tol_num/tol_den in one edit |
| `tol_den` | *(absent)* | Ratchet ratio leg denominator |
| `tol_abs` | *(absent)* | Ratchet absolute leg on the file-lines rows: or by this many lines, whichever is larger |
| `tol_abs_coc` | *(absent)* | Ratchet absolute leg on the function cognitive-complexity rows: or by this many points, whichever is larger (9.0.0; default 1 — the +10 lines leg never applied to a complexity row) |

`size_penalty_max` and `dead_indeg_ceil` retired in 1.10.0: the score is the extent law, and the split advisory's P_max is a constant of the core. A `ce.toml` that declares either is refused at load by name: `ce.toml [score] <key>: retired in 1.10.0 (the score no longer reads it); remove the key`.

## [structure]

| key | default | meaning |
|---|---|---|
| `layout` | *(absent)* | Declared directory weights the divergence axis judges against; keys are root-relative directories, "." the catch-all bin |

## [trend]

| key | default | meaning |
|---|---|---|
| `min_points` | *(absent)* | History points required before a slope is judged |
| `decline_floor_micro` | *(absent)* | Decline floor in millionths of the full scale per day (one point a day at scale 1000 = 1000); declaring it arms the trend fail bit |

## [rules]

| key | default | meaning |
|---|---|---|
| `class` | *(absent)* | Path classes with their own size and complexity lines (plan v2.13): an array of tables, each with a local `name`, its `globs` (the exclude list's dialect through the exclude list's own parser — gitignore syntax, `dir/` the directory's files; the first declared match owns a path, an unmatched path keeps the global table) and `knobs` — `file_lines_warn`, `file_lines_fail`, `cognitive_warn`, `cognitive_fail`, `fn_lines_warn`, `fn_lines_fail`, `ratchet_tolerance`, `cognitive_ratchet_tolerance`; an absent knob inherits the global line. The score reads the size and complexity three, the scan ladder the six lines — `cognitive_fail` (v2.24) among them, so a class may carry a complexity wall the rest of the tree does not — and `ratchet_tolerance` (5.1.0) is the class's own ADR-006 allowance in lines: declared, it replaces BOTH global legs, so `0` freezes the class at its current ceilings and the global `max(+2%, +10)` never applies; `cognitive_ratchet_tolerance` (6.4.0) is the same allowance for the fn-complexity rows alone — declared, it replaces `ratchet_tolerance` for those rows, so a class may freeze its lines and still allow complexity growth, or the reverse. At most 64 classes, each class's ladder must climb, and only a class's index and knobs ever cross the wire. Since 6.0.0 the baseline records a fingerprint of the WHOLE parsed config — every table, not just this one — and since O39 that fingerprint is the CANONICAL effective knob set: the values that differ from the shipped defaults, so comments, key order, a knob spelled at its default and an optional knob nobody declared leave it alone, and a class's `name` is a label outside it (a rename is silence); editing any effective knob fails `ce check` by name (`knobs_digest`) until `CE_ACCEPT_FENCE=1 ce baseline` re-pins the same ceilings under the new config (refused when anything else held) or `CE_ACCEPT_BASELINE=1` names a new floor, so neither a glob edit nor a `[score]` edit can move every line in silence. Since 6.4.0 `ce scan` judges the same fence (`knobs_digest` among its named conditions, exit 1), and the PreToolUse hook judges budgets with the SHIPPED thresholds, exclude list and classes while the config drifts, naming the fence in its deny reason — a drifted config is an unverified document, and a hook that kept any part of it would let the edit that produced the drift choose its own budget. Enabling classes changes what the score judges a file against — scores are not comparable across that switch |
| `file` | *(absent)* | The rules file `ce rules` judges and `ce query` builds on (plan v2.31 step 2): a path relative to the project root, never a knob — the knob fingerprint drops it (config::canonical rule 7), so naming or moving it touches no baseline. Unset = `ce.rules` at the root when it exists, and no file at all is zero assertions (`ce rules` says so and exits 0); a file named here must exist, and a missing one is refused by name. `ce query --file` and the MCP tools' `file` argument override it for one question |
| `pack.no_dir_cycles` | `false` | The built-in rule pack (plan v2.33): the `[rules.pack]` table switches on common architecture checks without writing CE Datalog. The core renders each declared item to CE Datalog — assertions and helper rules spelled `pack_…`, a reserved prefix (a rule of yours that defines one is program error 7) — and lexes that text between the prelude and the rules file, so `ce rules`, the MCP `rules` tool, the GUI's Query screen and `ce query` judge the pack beside the rules file's assertions, every violation a witness row with its proof; `ce query --prelude` prints the rendered text. Like `file`, the table is never a knob — the knob fingerprint drops it (config::canonical rule 7), so switching a check on touches no baseline. `true`: no two directories reference each other, directly or through others — `pack_no_dir_cycles(D, E)`, one row per pair, over the transitive closure of the prelude's `dir_ref` |
| `pack.fan_in_max` | *(absent)* | A file referenced by more than this many other files is a violation, `pack_fan_in_max(G, N)` (file nodes only, any reference kind); absent = not judged |
| `pack.fan_out_max` | *(absent)* | A file referencing more than this many other files is a violation, `pack_fan_out_max(F, N)` (file nodes only, any reference kind); absent = not judged |
| `pack.layers` | *(absent)* | Ordered globs, top layer first (the rules file's glob dialect, read through its own `in(F, "glob")`): a file in a lower layer may not reference a file in a higher one (file nodes only: an asset or a prose page a glob matches is no file) — one assertion `pack_layers_<i>_<j>(F, G)` per ordered pair i > j, a file belonging to every layer whose glob it matches. Fewer than two globs, more than 16, or a glob holding a quote or a newline is refused by name; a glob the dialect cannot read is an error at its place in the pack (`pack line:column`) |
| `pack.forbid` | *(absent)* | Pairs `[from, to]` of globs: a file matching the first may not reference a file matching the second (file nodes only) — `pack_forbid_<k>(F, G)` per pair, at most 64 pairs; a glob holding a quote or a newline is refused by name, and one the dialect cannot read is an error at its place in the pack |

## [tombstone]

| key | default | meaning |
|---|---|---|
| `tier` | *(absent)* | The tombstone class's own hook tier: observe / warn / ask / deny; unset = the core's factory value `deny` (plan v2.36 step 7, argued by the record in docs/FPR-TOMBSTONE.md: strict 4 of 852 events on this repository, 0 of 400 on requests). `[guard] mode` does not reach this class — a class with a key of its own decides at that key. `tier = "observe"` is the one-line way back: measured and recorded, silent. A site only an instruction made speaks at warn at most, whatever the tier. Any other value is refused at load by name, so a mistyped tier can never look armed |
| `budget` | *(absent)* | Sites one changeset may carry before the class's condition holds (`sites > budget`, judged by the core over tombstone/2); unset = the factory value 0, whether or not a tier is declared (plan v2.36 step 7), so a project that declares a tier and no budget speaks at that tier on the first site; the judgment reaches the observe feed either way |
| `ledger` | *(absent)* | Files declared to hold the changelog role, in the exclude list's dialect (`dir/` the directory's files): exempt whole and counted `declared` in the feed — the backstop for a ledger neither the path, the shape nor the segment witness reads |
| `terms` | *(absent)* | The repository's own vocabulary: words that never spell a name, whole or as a word of a compound (`pork` declared keeps `braise_pork` out and leaves `braise` in); matched case-insensitively |
| `instructions` | *(absent)* | Whether the UserPromptSubmit leg reads the prompt at all; unset = true. The leg records only fingerprints of the names a prompt asks to remove or avoid (keys and counts, never text), and the PreToolUse, Stop and `ce commitmsg` legs bind the live ones as one more tombstone source, a site only an instruction made capped at warn; `false` = nothing is read, no line is written and no leg binds an instructed name |

## [flow]

| key | default | meaning |
|---|---|---|
| `tier` | *(absent)* | The intra-function dead-code class's own hook tier (plan v2.31 step 5): observe / warn / ask / deny; unset = observe. `[guard] mode` does not reach this class, and a tier speaks only for a finding in a language the precision gate admitted (`flow::judged_mask`: the languages whose blind-reviewed exam passed), so a finding in any other language, and every unused parameter, stays advisory; the Stop leg never blocks at any tier, and `ce flow --check` exits 1 only at `deny` with a judged finding. Any other value is refused at load by name, so a mistyped tier can never look armed |

## [cancel]

| key | default | meaning |
|---|---|---|
| `tier` | *(absent)* | The cancel class's hook tier for every kind `[cancel.kinds]` does not name (plan v2.36 steps 5-7): code a change left in place but disabled, kind 0 `commented` (code lines that became comment lines or a bare string with the same text), kind 1 `switched` (kept code turned off by a new constant-false condition, or left after a jump statement where it can no longer run), kind 2 `overridden` (a kept write overridden by a new one before anything reads it, or a kept definition replaced by a new one of the same name), kind 3 `inverse` (one term added and subtracted in the same sum, or a statement directly undone by the next) and kind 4 `shell` (a unit that kept its signature and lost its body, or a parameter renamed to `_` plus its old name while its reads were cut): off / observe / warn / deny. Unset = each kind at the core's factory tier, set by the kind's own record in docs/FPR-RESIDUE.md: `commented` and `overridden` deny, `switched`, `inverse` and `shell` off. `off` = not measured: no hook leg reads a file for the kind or writes a line; `tier = "off"` is the one-line way back for the whole class. `ask` and any other value are refused at load by name |
| `kinds` | *(absent)* | A table of kind name → tier (`[cancel.kinds]`, plan v2.36 step 7): a kind named there judges at that tier whatever `tier` says, so a project turns one kind up or down without carrying the other four (`switched = "warn"`, `commented = "off"`). The tiers are `tier`'s four; a name that is no kind of the class is refused at load by name |
| `budget` | *(absent)* | Sites one changeset may carry before the cancel class's condition holds, one number for the class, judged by the core over cancel/1 per tier group: the deny kinds' sites block past it, the warn-or-deny kinds' sites are said past it, an observe kind's are recorded only (a warn kind never helps a block); unset = the factory value 0, whether or not a tier is declared (plan v2.36 step 7); the judgment reaches the observe feed either way |

## [deadcode]

| key | default | meaning |
|---|---|---|
| `block` | *(absent)* | The states that fail `ce deadcode --check` and `ce check` (`dead_added`), out of `"orphaned"` (the baseline's graph held the file and did not call it unreferenced) and `"born"` (that graph did not hold it); default empty — an unreferenced file is listed and blocks nothing (plan v2.35, the dead-file amendment). Every unreferenced file's state, root or dependent, is read against what `ce-baseline.json` records (`deadPoint`: the day's file nodes and the unreferenced ones among them, written by `ce baseline`); the unreferenced files in a listed state form a set whose roots block, so both commands fail exactly when that set is not empty. Declared while `ce-baseline.json` holds no comparison point, both commands refuse by name (exit 2) until `CE_ACCEPT_BASELINE=1 ce baseline .` writes one (then commit the file). `"standing"` is refused at load with its reason — the inventory never blocks: declare an entry or delete the file — and any other word by name. A file renamed after the baseline reads `born`. Order and repeats do not matter: the list enters the knob fingerprint as a sorted set, the empty default leaves it alone |

## [ui]

| key | default | meaning |
|---|---|---|
| `lang` | *(absent)* | The project's console language, `en` or `zh` (any other value is refused at load by name): the third selector — `--lang` wins, then `CE_LANG`, then this key — read where the console face loads its config, so `ce` commands, the hooks' refusal sentences and the git hooks answer in it; never `--help`, which renders before a project is known, and never the GUI, which keeps its own language button. Outside the knob fingerprint: a language moves no line |

