# CodeEraser

[![ci](https://github.com/skymanbp/CodeEraser/actions/workflows/ci.yml/badge.svg)](https://github.com/skymanbp/CodeEraser/actions/workflows/ci.yml) [![crates.io](https://img.shields.io/crates/v/codeeraser)](https://crates.io/crates/codeeraser) [![npm](https://img.shields.io/npm/v/codeeraser)](https://www.npmjs.com/package/codeeraser) [![license](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE) [![site](https://img.shields.io/badge/site-codeeraser.dev-e4574a)](https://codeeraser.dev) [![HOL Guard](https://img.shields.io/endpoint?url=https%3A%2F%2Fhol.org%2Fapi%2Fregistry%2Fbadges%2Fplugin%3Fslug%3Dskymanbp%252Fcodeeraser%26metric%3Drelease)](https://hol.org/registry/plugins/skymanbp%2Fcodeeraser?utm_source=hol_marketplace&utm_medium=plugins_badge&utm_campaign=plugins&utm_content=skymanbp%2Fcodeeraser&ref=plugin-author-ec38fa70) · English | **[中文](README.zh.md)**

> CodeEraser keeps an agent-written repo small and clean: a write that duplicates code or bloats a file is refused before it lands.

![The write-time guard refusing a write: an agent asks to create a new file, and CodeEraser answers with the indexed region that content already duplicates and the ordering that would pass instead](demo/out/hero.svg)

## What it does

LLM-assisted codebases drift the same way: the same function written twice, the same paragraph pasted into three files, files that only grow. CodeEraser refuses the write that would do that, before it reaches disk, with no model in the loop.

- A write that copies code already in the tree is refused, and the refusal names the region it duplicates.
- A write that grows a file past <!--ce:gate:size.file_lines_fail#digits-->750<!--/ce--> lines is refused the same way (a write that does not lengthen a file already past the line passes, so the file can be split step by step).
- A change that leaves residue of an erasure is refused the same way, at write time, at the end of the turn and at `ce precommit`: a sentence or label that writes an erased name back as an absence (`(no X)`, `X is no longer needed`), and code turned off instead of deleted — commented out, or overridden before anything reads it. Both ship at `deny` with a budget of 0.
- Everything else is a report or a gate: CI refuses the merge, and under `[guard] mode = "deny"` the Stop audit refuses the turn over duplicate blocks and `ce precommit` the commit (by default both record and do not refuse).

**Judges** Python, TypeScript/TSX, Rust, Go, Haskell, C, C++, Java, Lua, R, Markdown and HTML (<!--ce:count:langs#word-->thirteen<!--/ce--> language codes, <!--ce:count:grammars#word-->twelve<!--/ce--> tree-sitter grammars); JS, CSS, Vue, Svelte, shell and YAML files for size only; `.txt` for documentation duplication only.

**Runs as** CLI · GUI (<!--ce:count:screens#word-->eleven<!--/ce--> screens) · Claude Code plugin (<!--ce:count:hooks#word-->five<!--/ce--> hooks, <!--ce:count:skills#word-->one<!--/ce--> skill, <!--ce:count:commands#word-->one<!--/ce--> command, <!--ce:count:mcp_tools#word-->twenty-one<!--/ce--> read-only MCP tools) · pre-commit · CI.

## The effect: the same task, run twice

<!-- scoreboard:begin -->
| | Without CodeEraser | With CodeEraser |
|---|---:|---:|
| writes refused before they reached disk | 0 | **2** |
| duplicate clone blocks left behind | 4 | **0** |
| duplicated doc segments | 1 | **0** |
| removals still owed | 1 | **0** |
| check score | 752 | **1000** |

One seven-step task, two identical copies of the seed; the only variable is whether CodeEraser is in the loop — the write-time guard, the Stop audit, and, once the audit refuses, the eraser acting on its own plan. Both runs still end red — not on the same things.
<!-- scoreboard:end -->

A scripted agent replays one seven-step task (*discounts, a compact report, CSV and JSON output, money formatting*) on [`demo/seed`](demo/seed/README.md), a small invoicing service, once without CodeEraser and once with it. Every number above and every refusal below is `ce`'s verbatim output.

![With CodeEraser: two writes are denied at PreToolUse with the duplicated region named, the Stop audit then refuses to end the turn over the two blocks that slipped past, the repair it asks for lands, and the erase plan removes the verbatim doc twin](demo/out/with-codeeraser.svg)

<!-- vignettes:begin -->
**A copied helper, refused before the file exists.** Move 1 of the run above, on its own. The reason names the region the content duplicates and the ordering that would pass, so the refusal is actionable rather than a veto.

```console
$ Write invoicer/discount.py
✗ ce: content for <work>/invoicer/discount.py duplicates 1 indexed region(s): invoicer/money.py:6-18 (80 tokens). Reuse the existing implementation instead of re-writing it. Moving it? Trim the source region first: the probe verifies against the current tree, and the same write then passes.
```

**One line, two mouths.** `ce.toml` puts `invoicer/**` on `file_lines_fail = 40`. The write-time guard refuses the write that would cross it, and `ce scan` grades the same tree against the same number — one declaration, read by the hook and by CI.

```console
$ Write invoicer/invoice.py
✗ ce: <work>/invoicer/invoice.py is already past the hard budget of 40 at 51 lines; this write grows it to 93 (plan §4.1). A write that keeps or shrinks it passes: split it step by step.
$ ce scan .
FAIL invoicer/invoice.py:1 file-lines = 51 (limit 40) [invoicer/invoice.py]
warn invoicer/report.py:1 file-lines = 35 (limit 30) [invoicer/report.py]
scanned 9 files / 19 functions — 1 warn, 1 fail -> FAIL (failed: hard_line)
```
<!-- vignettes:end -->

The full table, both transcripts and the JSON behind them are in [`demo/README.md`](demo/README.md), replayed byte for byte in CI; the first real interception is recorded in [T1-INTERCEPT](docs/T1-INTERCEPT.md). The precision and recall points are frozen with their evaluation ledgers ([EVAL-SET](docs/EVAL-SET.md), [EVAL-SET-LANGS](docs/EVAL-SET-LANGS.md)).

## How it works

![How a verdict is made: Rust measures syntax units, token fingerprints and each unit's bag facts, documentation shingles, git windows and diffs, and the reference graph; Haskell judges structure and score, clones and same-role advice, documentation duplication, change verdicts (trajectory, audit, tombstone residue), liveness and erase, and flow, merge and architecture, one to three wire families per row; the gate and the per-family reports deliver the verdicts](docs/assets/judgment.en.svg)

<sub>Zoom and pan this diagram at [codeeraser.dev/how/#verdict](https://codeeraser.dev/how/#verdict).</sub>

- **Write-time clone guard:** normalized tokens winnowed at k = 25, w = 26, so any shared run of 50+ tokens is caught; import and load statements (the package clause and a Haskell module header among them) and a Python docstring that holds no code give no token, and a report keeps a run only with 50 tokens of its own (the core's coverage rule); only *novel* duplication is charged ([FPR-REPLAY](docs/FPR-REPLAY.md)).
- **Near-miss (T3) clones:** candidates from MinHash/LSH, judged in the core by tree edit distance at TSED ≥ 0.85.
- **Documentation duplication that survives rewording:** 5-word shingles, Jaccard ≥ 0.80 or a 50-word verbatim run.
- **Liveness:** per-language resolution ladders feed a reference graph; a four-way verdict comes back with a confidence code, and each unreferenced file is listed under the root it falls with.
- **Residue of an erasure:** a name a change erased and wrote back as an absence, read per sentence ([booklet 14](docs/reference/methodology/14-tombstone-residue-the-erased-name-conjunction.md)); code a change kept and disabled, in five kinds — commented out, switched off, overridden, added and undone, left as a shell ([booklet 20](docs/reference/methodology/20-cancel-residue-code-left-in-place-but-disabled.md)); each kind at the tier its own replay record earned ([FPR-RESIDUE](docs/FPR-RESIDUE.md)).
- **Instructions as evidence:** the UserPromptSubmit hook keeps fingerprints of the names a prompt asks to remove or avoid (keys and counts, never text); for that prompt and the next two they bind as one more residue source, said at warn at most.
- **The end of a turn speaks:** a Stop that does not block says one line to the person (`systemMessage`): writes probed and refused since the last stop, the duplicate blocks the change brought against HEAD, residue sites, and any warn-tier verdict.
- **Gate score:** 0–1000, the share of the tree's lines no finding names (seven axes name lines: size, complexity, clone, docdup, unreferenced, churn, cycles; <!--ce:count:default_axes#word-->six<!--/ce--> count by default, the unreferenced axis only when `[score.weights] deadcode` names it), held by the ADR-006 shrink-only ratchet (growth needs `max(+2 %, +10 lines)` or a named re-establish).
- **Deterministic:** no model anywhere; text crosses only the local `ce` → `ce-core` pipe, and the core opens no file.

The rest — same-role advice, Datalog queries and rules, intra-function dead code, merge suggestions, architecture, structure axes, erase — is on [codeeraser.dev/how](https://codeeraser.dev/how/) and in the methodology booklets.

## Install, run, update

- **Installer.** Each [release](https://github.com/skymanbp/CodeEraser/releases) ships <!--ce:count:installers#word-->five<!--/ce--> GUI installers (NSIS / AppImage / dmg) bundling the GUI, `ce` and the `ce-core` judgment core; the Windows installer runs `ce setup` (AppImage / dmg users run it once), which wires Claude Code. The <!--ce:count:binaries#word-->fifteen<!--/ce--> artifacts are unsigned by decision; verify with `sha256sum -c --ignore-missing SHA256SUMS`.
- **Homebrew / winget.** `brew install skymanbp/codeeraser/codeeraser`; `winget install skymanbp.CodeEraser` once winget-pkgs merges.
- **Claude Code plugin.** `/plugin marketplace add skymanbp/CodeEraser@release`, then `/plugin install codeeraser@codeeraser`.
- **CLI only, or from source.** Put `ce` and `ce-core` side by side on PATH; `cargo install codeeraser` builds `ce` only, so take `ce-core` from a release or build it with GHC <!--ce:tool:ghc#v-->9.14.1<!--/ce--> + cabal; `ce` finds the core as `CE_CORE_BIN` → a `ce-core` sibling → PATH, and `--core <path>` wins.
- **Updating.** `ce update` checks the latest release against its two-phase pins and `--yes` replaces the binaries ([RELEASE](docs/RELEASE.md)).

### Commands

| Command | What it reports / judges |
|---|---|
| `ce scan` / `ce dedup` | size and complexity metrics; T1/T2 clone blocks against the budget |
| `ce clone` / `ce docdup` | T3 near-miss clones; documentation duplication |
| `ce graph` / `ce deadcode` | reference sites and mentions; liveness verdicts |
| `ce churn` / `ce join` / `ce trend` | git-window churn; the three-signal join; score trajectory |
| `ce similar` | same-role units, ranked by the core; advice only |
| `ce query` / `ce rules` | Datalog over the index's facts; rules judged as a gate |
| `ce flow` | dead code inside functions, from the control-flow graph |
| `ce merge` | how a clone group would fold into one function; advice only |
| `ce arch` | directory layers, cycle cuts, clusters, change impact; advice only |
| `ce structure` | <!--ce:count:structure_axes#word-->eight<!--/ce--> structure axes and split pricing |
| `ce check` / `ce baseline` | the ratchet and score floor, <!--ce:count:fail_conditions#word-->seven<!--/ce--> named fail conditions |
| `ce erase` | the deterministic two-phase eraser; dry run by default |
| `ce update` | latest release vs this build; `--yes` installs it |
| `ce doctor` / `ce setup` / `ce eject` / `ce mcp` | machine state; Claude Code wiring; uninstall; the MCP server |

Output is English by default and Chinese under `--lang zh`, `CE_LANG=zh` or `[ui] lang = "zh"`. `[[rules.class]]` in `ce.toml` gives one glob set its own lines and ratchet tolerance ([ce.toml reference](docs/reference/ce-toml.md)).

## Three faces, one product

Every capability reaches the CLI, the GUI and the plugin with its MCP server, or is a named omission; the `face_parity` gate derives the sets from the code.

<details><summary>Capability × face table</summary>

<!-- parity:begin -->
| capability | report document (core catalogue) | CLI | GUI (screen · commands) | plugin (hooks · MCP · commands · skills) |
|---|---|---|---|---|
| size / complexity / readability metrics | `scan` | `ce scan` | `reports`, `scan_report` | MCP `scan` |
| T1/T2 clone blocks | `dedup` | `ce dedup` | `reports`, `candidates`, `dedup_report` | MCP `check_duplication` |
| T3 near-miss clones | `clone` | `ce clone` | `reports`, `clone_report` | MCP `clone` |
| the unit universe T3 judges | `clone-units` | `ce clone --units` | `reports`, `clone_report` | MCP `clone` |
| documentation duplication | `docdup` | `ce docdup` | `reports`, `docdup_report` | MCP `docdup` |
| reference sites | `sites` | `ce graph --sites` | `reports`, `sites_report` | MCP `graph_sites` |
| the mention universe | `mentions` | `ce graph --mentions` | — CLI only: the census behind the symbol advisory, which every face of `deadcode` carries | — CLI only: the MCP `deadcode` tool carries the advisory the census feeds |
| liveness verdicts + symbol advisory | `deadcode` | `ce deadcode` | `reports`, `deadcode_report` | MCP `deadcode` |
| graph screen (canvas + liveness) | `graphscreen` | — GUI only: the canvas is a picture; the same judgment's CLI and MCP faces are `deadcode` | `graph`, `graphscreen_report` | — GUI only: the MCP face of the same judgment is `deadcode` |
| git-window churn | `churn` | `ce churn` | `reports`, `churn_report` | MCP `churn` |
| three-signal join | `join` | `ce join` | `candidates`, `join_report` | MCP `join` |
| tree-scale structure (split pricing) | `structure` | `ce structure` | `structure`, `structure_report` | MCP `structure` |
| score trajectory | `trend` | `ce trend` | `trend`, `trend_report` | MCP `trend` |
| score, ratchet and floor | `check` | `ce check` | `score`, `check_report` | MCP `check` |
| same-role advisor (similar units, associative view) | `similar` | `ce similar` | `similar`, `similar_report` | MCP `similar_units` |
| code query and architecture rules | `query`, `rules` | `ce query`, `ce query --prelude`, `ce rules` | `query`, `query_report`, `query_prelude`, `rules_report` | MCP `query`, MCP `rules` |
| intra-function dead code (unreachable, dead stores, unused locals and parameters) | `flow` | `ce flow`, `ce flow --check` | `reports`, `flow_report`, `flow_kinds` | MCP `flow` |
| clone merge suggestions (anti-unification) | `merge` | `ce merge` | `reports`, `merge_report` | MCP `merge_suggestions` |
| architecture analysis (layers, cuts, clusters, impact) | `arch` | `ce arch` | `reports`, `arch_report` | MCP `architecture` |
| baseline writes | — | `ce baseline` | — CLI only: a machine surface never writes a baseline | — |
| erase plan | `erase` | `ce erase` | `erase`, `erase_preview` | MCP `erase`, skill `erase` |
| erase apply | — | `ce erase --apply` | `erase`, `erase_apply` | — no MCP face: applying is a human act |
| erase audit log | `erase-trail` | `ce erase --log` | `erase`, `erase_log_report` | MCP `erase_log` |
| machine state and guard-class tiers | — | `ce doctor` | `doctor`, `doctor_report` | MCP `doctor` |
| update check | — | `ce update` | `update`, `update_check` | MCP `update_check`, `/codeeraser:update`, hook `SessionStart` |
| update apply | — | `ce update --yes` | `update`, `update_apply` | — the plugin's copy is re-pinned by `/plugin update codeeraser` |
| write-time guard | — | `ce probe --hook` (guard · flow · tombstone · cancel) | — hooks are the plugin's face; flow, tombstone and cancel judge the write inside the hook, so no report family of their own — their tiers ride every face's doctor | hook `PreToolUse` |
| asked-write settlement | — | `ce settle --hook` | — hooks are the plugin's face | hook `PostToolUse` |
| prompt instruction reading (fingerprints only) | — | `ce prompt --hook` | — hooks are the plugin's face | hook `UserPromptSubmit` |
| stop audit / git hooks | — | `ce audit --hook` (guard · flow · tombstone · cancel), `ce precommit` (guard · flow · tombstone · cancel), `ce commitmsg` (guard · flow · tombstone · cancel) | — hooks are the plugin's face; precommit and commitmsg are git's; tombstone and cancel judge the changeset inside them, their tiers on every face's doctor; the Stop's one line to the person (`systemMessage`) is the hook's own voice | hook `Stop` |
| session health line | — | `ce health --hook` | — hooks are the plugin's face | hook `SessionStart` |
| project daemon | — | `ce daemon`, `ce ping` | — started lazily by every face | — |
| read-only report server | — | `ce mcp` | — the plugin registers it | `.mcp.json` |
| uninstall | — | `ce eject` | — CLI only | — |
| Claude Code wiring | — | `ce setup`, `ce setup --unwire` | — CLI only: the Windows installer calls it, AppImage / dmg users run it once | — |
| root anchoring | — | — every command and hook anchors through `root` | `default_root`, `resolve_root` | — |
<!-- parity:end -->

</details>

## Tech stack and philosophy

![Architecture: the repository is parsed and fingerprinted by the Rust measurement side (tree-sitter, the SQLite fingerprint index kept warm by a per-project daemon, the reference graph, git windows), crosses one NDJSON wire of seventeen families to the Haskell judgment core with its policy shipped as data, and the same reports are rendered by five faces: terminal, GUI, MCP server, Claude Code hooks, CI](docs/assets/architecture.en.svg)

<sub>Zoom and pan this diagram at [codeeraser.dev/#architecture](https://codeeraser.dev/#architecture).</sub>

- **Rust <!--ce:tool:rust#v-->1.94.1<!--/ce-->** (edition <!--ce:tool:edition#name-->2024<!--/ce-->): tree-sitter <!--ce:tool:tree_sitter#vminor-->0.27<!--/ce--> with <!--ce:count:grammars#word-->twelve<!--/ce--> grammars, rusqlite <!--ce:tool:rusqlite#vminor-->0.40<!--/ce--> (index schema <!--ce:ver:schema.index#digits-->17<!--/ce--> / GRAPH_REV <!--ce:ver:graph_rev#digits-->28<!--/ce--> / MENTION_REV <!--ce:ver:mention_rev#digits-->4<!--/ce-->), a per-project daemon.
- **Haskell (GHC <!--ce:tool:ghc#v-->9.14.1<!--/ce-->)**: `ce-core`, every judgment family. **Tauri <!--ce:tool:tauri#digits-->2<!--/ce-->**: the GUI over the same crate.
- **One wire:** NDJSON over stdio (proto <!--ce:ver:proto#v-->10.2.0<!--/ce-->, <!--ce:count:families#word-->seventeen<!--/ce--> families); the daemon speaks its own protocol (<!--ce:ver:daemon#v-->2.6.0<!--/ce-->).
- **Design rules:** ADR-001 … ADR-009 (Rust frontend, parse layer in Rust, lazy daemon, cheap PreToolUse, two clone layers, shrink-only ratchet, pinned distribution, policy as Haskell data, derived documentation facts) in [DEVELOPMENT_PLAN](docs/DEVELOPMENT_PLAN.md).
- **Philosophy.** Measure in Rust, decide and write in Haskell, print everywhere else. Nothing asks a model anything; hooks fail open and say so; documentation is generated or gated, including the <!--ce:count:booklets#word-->twenty<!--/ce-->-booklet [methodology](docs/reference/methodology.md), and every push runs the <!--ce:count:gates#word-->seven<!--/ce--> product gates on this tree.

## Known limits

PreToolUse shapes behaviour; it is not a security wall (shell writes bypass it; CI is the backstop, and the Stop audit too under `[guard] mode = "deny"`). The probe matches a write against the index as it stands and does not refresh it: a file created or changed outside Write/Edit (a shell command, an editor, `git`) becomes a duplicate source at the next whole run (`ce dedup`, the Stop audit). Hooks fail open on internal errors and on a hook envelope over 4 MiB (the largest writes pass unjudged), and record the degradation.

- **Languages.** AST judgment uses the <!--ce:count:grammars#word-->twelve<!--/ce--> grammars above; Markdown and HTML are judged by the documentation and graph rules, `.txt` by documentation duplication only; T4 clones are not promised.
- **Advice, never a verdict.** Symbol-level liveness, `ce similar`, `ce merge` and `ce arch` never fail a gate; a guard class stays `observe`, or off, until its own false-positive record argues more. The records have argued `deny` for the tombstone class and for the cancel kinds `commented` and `overridden` — the last on a single true site, with 0 false blocks in 4,000 events — and a site only an instruction made is said at warn at most, because its record holds no event.
- **Residue defaults, one line back.** The tombstone class and the two cancel kinds refuse from the first site (budget 0), and so does any residue tier a project declares without a budget; `[tombstone] tier = "observe"`, `[cancel] tier = "off"` or `[cancel.kinds] <kind> = "<tier>"` turns each back. A project that had spelled `[tombstone] tier = "observe"` or `"deny"`, `[tombstone] budget = 0` or `[cancel] budget = 0` reads `FAIL (failed: knobs_digest)` on its first `ce check` after upgrading; `CE_ACCEPT_FENCE=1 ce baseline .` re-pins it. An instruction is read by its words, never by the scope it left unsaid.
- **Lines, not findings.** The score counts the lines some finding names, each line once however many findings name it: one long duplicated file weighs more than many short ones, and a second finding on lines already named does not lower it further. With the unreferenced axis off (the default), an unreferenced file is an ordinary clean file: deleting one shrinks L and can lower the score; `[score.weights] deadcode = 1` counts its lines as findings again.
- **A span is first token to last.** A clone block's printed span runs from its first token's line to its last, so it can name the comment, docstring and import lines between them, which carry no token (a head declaration never starts or ends a span); the score counts those lines like any other line the block names.
- **Lines not drawn.** `cognitive_fail` defaults to 0 (complexity only warns), and `ce structure` has no score floor.
- **What the text names.** Liveness reads the references a file spells. A load whose target is computed (`require(prefix .. name)`, `import("./lib/" + name)`) or a star import whose `__all__` is not all literal draws no edge for what it does not spell: the file stays unreferenced and its language cannot vouch for it. Unreferenced is not unused, so the default lists such a file and fails nothing; a project that wants new ones blocked declares `[deadcode] block` and commits a baseline. Nor is it a deletion licence: a file nothing references may still be run by name or found by a tool's convention (the eight conventions the dead-file exam passed, among them `setup.py`, Sphinx's `conf.py`, `package-info.java` and a Next.js `app/` page, are entries; a convention the product does not list is not), so `ce erase` deletes no whole file and erases only byte-identical documentation spans. Entry points declared in `setup.cfg` or a non-root `pyproject.toml` are not read, and [booklet 06](docs/reference/methodology/06-graph-liveness-and-dead-code-verdicts.md) lists the other reference forms and entry families the graph does not read (a file reached only by `include!`, a script run by its path, a worker loaded by `new URL(...)`, among others), each with its remedy: `[graph] entry_globs`, or `ce:allow(deadcode) -- <why>` in the file.
- **Distribution.** A release builds <!--ce:count:platforms#word-->five<!--/ce--> targets; `ce setup` wires nothing from an elevated account that is not the logged-in user (exit 13); judging this repository needs the `cli/tests` submodule seated.
- **One wire line.** A request line to the core is at most <!--ce:gate:wire.line_bytes#digits-->134,217,728<!--/ce--> bytes; larger requests split into batches, and an oversized item is refused by name, never truncated.

Scores are not comparable across a `[[rules.class]]` switch, across a named re-establish that moves `softLine`, or across these releases: v0.7.3 → v1.0.0, v1.2.0 → v1.3.0, v1.3.x → v1.4.0, v1.6.0 → v1.7.0, v1.7.4 → v1.8.0, v1.8.0 → v1.9.0 (1.9.1 and 1.9.2 are comparable with 1.9.0), v1.9.x → v1.10.0 (the score became the share of lines no finding names, and the unreferenced axis weighs 0 unless named; 1.10.1 is comparable with 1.10.0), v1.10.1 → v1.10.2 (Python docstrings give no clone token and are read past a leading comment; a docstring or a comment block, in any language, keeps the prose under a tilde title underline; 1.10.3 is comparable with 1.10.2); 1.11.0's scores are comparable with 1.10.3, but its flow findings are not on trees holding the constructs its seventeen lowering definitions read, and its residue classes refuse where 1.10.3 recorded; the reasons are in [CHANGELOG](CHANGELOG.md).

## Documentation

- [CLI reference](docs/reference/cli.md) · [ce.toml reference](docs/reference/ce-toml.md) (generated from the binary and the config schema; drift reddens CI) · [Methodology](docs/reference/methodology.md) (<!--ce:count:booklets#word-->twenty<!--/ce--> booklets, cited to implementation lines) · [structure axes](docs/reference/structure-axes.md) · [size advisory](docs/reference/size-advisory.md) · [erase contract](docs/reference/erase.md) · [GUI reference](docs/reference/gui.md) · [plugin](plugin/README.md) · [demo](demo/README.md)
- [DEVELOPMENT_PLAN](docs/DEVELOPMENT_PLAN.md) · [EVAL-SET](docs/EVAL-SET.md) · [EVAL-SET-SIMILAR](docs/EVAL-SET-SIMILAR.md) · [EVAL-SET-LANGS](docs/EVAL-SET-LANGS.md) · [EVAL-SET-FLOW](docs/EVAL-SET-FLOW.md) · [language-expansion](docs/reference/language-expansion.md) · [FIELD-TEST](docs/FIELD-TEST.md) · [PERF-BUDGET](docs/PERF-BUDGET.md) · [FPR-REPLAY](docs/FPR-REPLAY.md) · [FPR-TOMBSTONE](docs/FPR-TOMBSTONE.md) · [FPR-RESIDUE](docs/FPR-RESIDUE.md) · [FPR-L2](docs/FPR-L2.md) · [T1-INTERCEPT](docs/T1-INTERCEPT.md) · [contracts/VERSIONING.md](contracts/VERSIONING.md) · [docs/RELEASE.md](docs/RELEASE.md) (wire SemVer and the two-phase release runbook)
- Website: [codeeraser.dev](https://codeeraser.dev) · [how it works](https://codeeraser.dev/how/) · [math](https://codeeraser.dev/math/) · [stack](https://codeeraser.dev/stack/) <!-- ce:allow(docdup) -- the documentation links are one set, listed in both languages -->

## License

Apache-2.0; see [LICENSE](LICENSE). Third-party inventory in [NOTICE](NOTICE) (regenerated and gated in CI). The test suite lives in [skymanbp/CodeEraser-tests](https://github.com/skymanbp/CodeEraser-tests); clone with `--recurse-submodules`. "CodeEraser"™ is a trademark of skymanbp; per Apache-2.0 §6 the license covers the code, not the name.
