<!-- GENERATED — do not edit. Regenerate: CE_BLESS=1 cargo test --manifest-path cli/Cargo.toml --test it docs_gate::. CI reddens when this file drifts from its regeneration. Length rides the CLI surface (a machine-generated projection, the hs_boot stance), so the scan's file-lines warn on the CLI page is an accounted standing warn, not maintained prose over budget. -->

# `ce` command reference

Every block below is the binary's own `--help` output (English face; `--lang zh`, `CE_LANG=zh` or the project's `[ui] lang = "zh"` in ce.toml switches the console at runtime, in that order of precedence).

A `[ROOT]` names the analysis SCOPE; the project's state (`ce.toml`, `ce-baseline.json`, `.ce/`) belongs to the nearest ancestor holding a `ce.toml` or a `.git`. A scope below that project keeps its own index at `.ce/scope/<scope>/index.db` and its report paths stay relative to the scope; the project's shared `.ce/index.db`, the one the hooks read, is written only by a run rooted at the project. Every path git answers is read relative to the root, so a `ce.toml` project below git's toplevel sees its own history.

A core is killed after `CE_CORE_DEADLINE_SECS` s (default 60) without progress (request bytes taken or CPU spent) or past `CE_CORE_CPU_BUDGET_SECS` CPU s (default 600) on one request; the command fails naming the request (kind, line bytes), the bytes written, the core's CPU and its page faults on the request (page-ins on macOS).

## ce

```text
CodeEraser — erase LLM-induced code & document entropy

Usage: ce [OPTIONS] <COMMAND>

Commands:
  doctor     Environment + project health: ce-core handshake, definition package, project status line, degradation counter (never starts the daemon); exit 2 unless both the handshake and the package hold
  scan       Measure size / complexity / readability metrics; levels graded by the core
  churn      Time-dimension metrics: append vs rewrite, windowed churn, co-change pairs (report-only; the join consumes them). Costs minutes on the default window — a git subprocess per commit and a blame per touched file; progress rides stderr
  graph      Dependency-graph subsystem: --sites lists reference sites (resolution-free); --mentions refreshes the mention universe and reports its header; liveness lives under `ce deadcode`
  deadcode   Judge liveness over the cached reference graph: the ladder's edges, the core's four-way verdicts, the unreferenced files grouped under their roots (each file's state and the gate's answer), and the symbol-level advisory (declarations no other file spells — never a verdict)
  clone      T3 near-miss clone judgment: tree edit distance via the core's clone/1; --units lists the cached unit universe instead
  docdup     Documentation-duplication judgment: exact Jaccard via the core's docdup/1 over the cached live segments
  join       Three-signal join: similarity + graph position + per-unit churn, file and unit tiers (report-only). Costs a churn window plus a full index — minutes; progress rides stderr
  structure  Tree-scale structure judgment: entropy, axes and findings via the core's structure/1 (report-only)
  trend      Score trajectory over mainline history: per-commit absolute check score, cached in the index, rebuildable. Each uncached commit is a full check in a temp worktree — bound a cold run with --batch; progress rides stderr
  similar    Same-role advisor: the units most like one unit (or a text), ranked and role-bitted by the core's similar/1 over the index's term bags; --widen adds the PPMI associative view (advisory, never a verdict)
  query      Code query: one question in CE Datalog over the index's facts (files, references, units, clones, mentions, classes), answered by the core's query/1 with every answer's derivation under --why; a program error exits 2 (report-only)
  rules      Architecture rules as a gate: every `assert` in the rules file (ce.rules at the root, or `[rules] file`) judged by the core's query/1, each violation with its witness and derivation; any violation exits 1, a program error 2
  flow       Dead code inside functions (unreachable statements, dead stores, unused locals and parameters) judged by the core's flow/1; --check is its own gate at `[flow] tier` deny (never part of `ce check`); unused parameters stay advisory
  merge      Clone-merge suggestions: every clone group (T1/T2 families, T3 pairs) anti-unified by the core's merge/1 — the parameters a merged function takes, the member kept, the lines saved, and feasible or why not (advisory, never a verdict)
  arch       Architecture analysis: the directory layers and the arcs to cut out of their cycles, the file clusters and the files outside their cluster's directory, per-directory fan-in / fan-out / instability, and under --impact the files a change reaches — judged by the core's arch/1 (advisory, never a gate)
  erase      Deterministic two-phase eraser: plan what is provably safe to erase via the core's erase/1; dry-run by default
  check      The ratchet gate: judge the repo against ce-baseline.json — ratchet OR --fail-under floor, either alone fails, and the console names the held conditions; a subdirectory scopes the measurement (nothing is persisted)
  baseline   Persist the core's newBaseline as ce-baseline.json, at the project root only. Three named acts: none — the violation set may only shrink; CE_ACCEPT_FENCE=1 — a held fence condition alone (knobs_digest, rows_dropped) is re-pinned under the declared knobs; CE_ACCEPT_BASELINE=1 — re-establish from the current tree, the one act that creates a missing file. A degraded judgment is never persisted
  dedup      Detect T1/T2 clones via the winnowing fingerprint index
  daemon     Run the per-project daemon in the foreground; normally lazy-started by `ce ping` / hook probes
  ping       Round-trip a ping through the project daemon (lazy-starts it)
  probe      PreToolUse cheap gate: read the hook envelope on stdin, probe the daemon, emit a permission decision per ce.toml [guard] — and judge the tombstone and flow classes at their own [tombstone] and [flow] tiers, and each cancel kind at its own tier ([cancel.kinds], [cancel] tier, or the factory value)
  settle     PostToolUse leg: read the hook envelope on stdin; ask a daemon already running to re-measure the written file in the shared index (never starts one), and when this session's PreToolUse answered `ask` for the same tool call, record that the tool ran. Never speaks
  prompt     UserPromptSubmit leg: read the hook envelope on stdin; record the names the prompt asks to remove or avoid as fingerprints only (keys and counts, never text). Never speaks
  audit      Stop audit: net LOC + duplicate blocks touching changed files + tombstone tier/budget + each cancel kind's tier and the budget + same-role advisory; blocks the stop only on a deny verdict past its budget, else says one summary line to the user (systemMessage)
  health     SessionStart health line + daemon warm-up
  precommit  pre-commit gate: staged net LOC, touched duplicates and the tombstone and cancel classes over the staged set (exit 1 in deny mode when duplicates are touched, or when the tombstone class or a cancel kind at deny is past its budget). FAIL-OPEN: with no reachable ce-core, or a ce.toml it cannot read, it reports the skip and exits 0 — a CI-facing gate that passes on a missing core
  commitmsg  commit-msg gate: `ce precommit` re-run with the message file git hands the hook as one more surface — a removed name argued away in the message is a tombstone site like one in a README (feed and reason name it COMMIT_EDITMSG:line). Wire it as .git/hooks/commit-msg running `ce commitmsg "$1"`; a PR body saved to a file is the same surface (a CI recipe, not a hook)
  mcp        MCP server over stdio: the read-only report face of every judgment family, plus this machine's and this build's own diagnostics — none of the tools can write
  eject      Uninstall project state: .ce/, baseline, pins (dry-run default)
  update     Check for a newer release (exit 0 current / 1 available / 2 unknown); --yes replaces ce and ce-core in place, verified against the release commit's own SHA256 pins — never a copy the plugin or cargo owns (those name their own update); with --yes: exit 0 updated or already current, 2 nothing placed
  setup      Wire this machine's Claude Code to the plugin (register the marketplace at its `release` ref, install) and say whether this binary's directory is on PATH; the installers call it, AppImage / dmg users run it once; --unwire removes only what it added. Exit 0 wired (a marker that could not be written is said on the same line) or unwired · 5 already registered, kept and refreshed · 10 no Claude Code · 11 marketplace add failed · 12 install failed, or with --unwire a removal failed · 13 the elevated account is not the logged-in user (nothing done)
  help       Print this message or the help of the given subcommand(s)

Options:
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
  -V, --version      Print version
```

## ce doctor

```text
Environment + project health: ce-core handshake, definition package, project status line, degradation counter (never starts the daemon); exit 2 unless both the handshake and the package hold

Usage: ce doctor [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Project root to report on (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help             Print help
```

## ce scan

```text
Measure size / complexity / readability metrics; levels graded by the core

Usage: ce scan [OPTIONS] [PATH]

Arguments:
  [PATH]  Directory to scan (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json, sarif]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help             Print help
```

## ce churn

```text
Time-dimension metrics: append vs rewrite, windowed churn, co-change pairs (report-only; the join consumes them). Costs minutes on the default window — a git subprocess per commit and a blame per touched file; progress rides stderr

Usage: ce churn [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Repository root (default: current directory)

Options:
      --days <DAYS>      History window in days [default: 14]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --format <FORMAT>  [default: console] [possible values: console, json]
  -h, --help             Print help
```

## ce graph

```text
Dependency-graph subsystem: --sites lists reference sites (resolution-free); --mentions refreshes the mention universe and reports its header; liveness lives under `ce deadcode`

Usage: ce graph [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --sites            List reference sites
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --mentions         Refresh the mention universe (every text file the tree could reference a name from) and report what it holds
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --format <FORMAT>  [default: console] [possible values: console, json]
  -h, --help             Print help
```

## ce deadcode

```text
Judge liveness over the cached reference graph: the ladder's edges, the core's four-way verdicts, the unreferenced files grouped under their roots (each file's state and the gate's answer), and the symbol-level advisory (declarations no other file spells — never a verdict)

Usage: ce deadcode [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to judge (default: current directory)

Options:
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --format <FORMAT>  [default: console] [possible values: console, json]
      --check            Exit 1 when an unreferenced file is in a state `[deadcode] block` names (the files that block are the roots of those files); exit 2 when the judgment degraded, or a block is declared and ce-baseline.json holds no comparison point; with nothing declared an unreferenced file is listed and fails nothing
  -h, --help             Print help
```

## ce clone

```text
T3 near-miss clone judgment: tree edit distance via the core's clone/1; --units lists the cached unit universe instead

Usage: ce clone [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --units            List the unit universe instead of judging
  -h, --help             Print help
```

## ce docdup

```text
Documentation-duplication judgment: exact Jaccard via the core's docdup/1 over the cached live segments

Usage: ce docdup [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --check            Exit 1 when any duplication is reported (the CI dogfood gate)
  -h, --help             Print help
```

## ce join

```text
Three-signal join: similarity + graph position + per-unit churn, file and unit tiers (report-only). Costs a churn window plus a full index — minutes; progress rides stderr

Usage: ce join [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --days <DAYS>      Churn window in days [default: 14]
  -h, --help             Print help
```

## ce structure

```text
Tree-scale structure judgment: entropy, axes and findings via the core's structure/1 (report-only)

Usage: ce structure [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>   [default: console] [possible values: console, json]
      --lang <LANG>       Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>       Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>           Index database path (default: <root>/.ce/index.db)
      --deep              Also roll clone blocks and dead units up per directory and judge the S6 redundancy axis (runs the dedup census and the liveness judgment; absent = the axis is honestly unjudged)
      --days <DAYS>       Judge the S5 doc-staleness axis over this git window in days (docs whose referenced code changed after their last edit; absent = the axis is honestly unjudged)
      --split-candidates  Price a split for every judged file past the committed soft line: the best seam with its ROI, or an exemption whose numbers say why the file stays whole
  -h, --help              Print help
```

## ce trend

```text
Score trajectory over mainline history: per-commit absolute check score, cached in the index, rebuildable. Each uncached commit is a full check in a temp worktree — bound a cold run with --batch; progress rides stderr

Usage: ce trend [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>    [default: console] [possible values: console, json]
      --lang <LANG>        Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>        Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>            Index database path (default: <root>/.ce/index.db)
      --commits <COMMITS>  Mainline window: newest N first-parent commits [default: 30]
      --batch <BATCH>      Measure at most this many uncached commits per run (absent = all of them; the GUI passes small batches for progress)
  -h, --help               Print help
```

## ce similar

```text
Same-role advisor: the units most like one unit (or a text), ranked and role-bitted by the core's similar/1 over the index's term bags; --widen adds the PPMI associative view (advisory, never a verdict)

Usage: ce similar [OPTIONS] <--at <AT>|--text <TEXT>|--unit <UNIT>> [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --at <AT>          The unit holding `file:line` (path relative to the root)
      --text <TEXT>      Free text: its words as name and doc evidence (no shape or callee, so the core's role bit stays false)
      --unit <UNIT>      A unit by key (`name/arity`); an ambiguous key refuses by name
      --widen            Add the associative view: candidates the PPMI-widened query reaches that the bare query does not, tagged
  -h, --help             Print help
```

## ce query

```text
Code query: one question in CE Datalog over the index's facts (files, references, units, clones, mentions, classes), answered by the core's query/1 with every answer's derivation under --why; a program error exits 2 (report-only)

Usage: ce query [OPTIONS] [BODY] [ROOT]

Arguments:
  [BODY]  The question, a query body (`dead(F)`; `?-` and the final `.` may be left out); required unless --prelude
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --why              Carry every answer's derivation (a violation always does)
      --file <FILE>      The rules file whose rules the question builds on (default: `[rules] file`, else ce.rules at the root when it exists)
      --prelude          Print the built-in prelude, then the `[rules.pack]` program the core renders from ce.toml when one is declared, and exit
  -h, --help             Print help
```

## ce rules

```text
Architecture rules as a gate: every `assert` in the rules file (ce.rules at the root, or `[rules] file`) judged by the core's query/1, each violation with its witness and derivation; any violation exits 1, a program error 2

Usage: ce rules [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --file <FILE>      The rules file to judge (default: `[rules] file`, else ce.rules at the root; absent = the `[rules.pack]` assertions alone, zero when none is declared)
      --why              Carry every query answer's derivation too
  -h, --help             Print help
```

## ce flow

```text
Dead code inside functions (unreachable statements, dead stores, unused locals and parameters) judged by the core's flow/1; --check is its own gate at `[flow] tier` deny (never part of `ce check`); unused parameters stay advisory

Usage: ce flow [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --check            Exit 1 when `[flow] tier` is deny and a judged finding stands (unused parameters are advisory and never count)
      --kind <KIND>      Show only these kinds, comma-separated: a kind the core's flow catalogue lists; an unknown name is refused with the list. The counts stay whole
  -h, --help             Print help
```

## ce merge

```text
Clone-merge suggestions: every clone group (T1/T2 families, T3 pairs) anti-unified by the core's merge/1 — the parameters a merged function takes, the member kept, the lines saved, and feasible or why not (advisory, never a verdict)

Usage: ce merge [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --group <GROUP>    Print one group alone on the console (its number in the document); the JSON document is always whole
  -h, --help             Print help
```

## ce arch

```text
Architecture analysis: the directory layers and the arcs to cut out of their cycles, the file clusters and the files outside their cluster's directory, per-directory fan-in / fan-out / instability, and under --impact the files a change reaches — judged by the core's arch/1 (advisory, never a gate)

Usage: ce arch [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --impact <IMPACT>  Trace the files that depend on this one (root-relative; repeatable)
  -h, --help             Print help
```

## ce erase

```text
Deterministic two-phase eraser: plan what is provably safe to erase via the core's erase/1; dry-run by default

Usage: ce erase [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --apply            Actually erase what the plan names (requires a git repository, a clean worktree, and unchanged targets; default is dry-run)
      --check            Gate mode: exit 1 when the plan holds ANY eraseable row (the self-repo keeps itself clean)
      --log              Read the audit trail of applied erases (.ce/erase-log.ndjson) instead of planning; exit 1 when a line cannot be read
  -h, --help             Print help
```

## ce check

```text
The ratchet gate: judge the repo against ce-baseline.json — ratchet OR --fail-under floor, either alone fails, and the console names the held conditions; a subdirectory scopes the measurement (nothing is persisted)

Usage: ce check [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>          [default: console] [possible values: console, json]
      --lang <LANG>              Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>              Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>                  Index database path (default: <root>/.ce/index.db)
      --days <DAYS>              Churn window in days (omit = churn tables stay empty)
      --fail-under <FAIL_UNDER>  Fail when the score lands under this per-mille floor
      --roast                    Append a roast line to the console verdict (easter egg)
  -h, --help                     Print help
```

## ce baseline

```text
Persist the core's newBaseline as ce-baseline.json, at the project root only. Three named acts: none — the violation set may only shrink; CE_ACCEPT_FENCE=1 — a held fence condition alone (knobs_digest, rows_dropped) is re-pinned under the declared knobs; CE_ACCEPT_BASELINE=1 — re-establish from the current tree, the one act that creates a missing file. A degraded judgment is never persisted

Usage: ce baseline [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Directory to analyze (default: current directory)

Options:
      --format <FORMAT>  [default: console] [possible values: console, json]
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>          Index database path (default: <root>/.ce/index.db)
      --days <DAYS>      Churn window in days (omit = churn tables stay empty)
  -h, --help             Print help
```

## ce dedup

```text
Detect T1/T2 clones via the winnowing fingerprint index

Usage: ce dedup [OPTIONS] [PATH]

Arguments:
  [PATH]  Directory to index (default: current directory)

Options:
      --format <FORMAT>              [default: console] [possible values: console, json, sarif]
      --lang <LANG>                  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>                  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --db <DB>                      Index database path (default: <path>/.ce/index.db)
      --min-tokens <MIN_TOKENS>      Report threshold in normalized tokens (default: the winnowing guarantee threshold, 50; with --check: default or tighter only)
      --min-distinct <MIN_DISTINCT>  Diversity floor: suppress blocks with fewer unique tokens (default 7, from measured calibration; 0 disables; with --check: default or tighter only)
      --check                        Only-shrink ratchet: exit 1 when clone blocks exceed the ce.toml [dedup] budget (the comparison is the core's verdict; a degraded judgment refuses to gate at all and exits 2)
  -h, --help                         Print help
```

## ce daemon

```text
Run the per-project daemon in the foreground; normally lazy-started by `ce ping` / hook probes

Usage: ce daemon [OPTIONS] <ROOT>

Arguments:
  <ROOT>  Project root to serve

Options:
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce ping

```text
Round-trip a ping through the project daemon (lazy-starts it)

Usage: ce ping [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Project root (default: current directory)

Options:
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce probe

```text
PreToolUse cheap gate: read the hook envelope on stdin, probe the daemon, emit a permission decision per ce.toml [guard] — and judge the tombstone and flow classes at their own [tombstone] and [flow] tiers, and each cancel kind at its own tier ([cancel.kinds], [cancel] tier, or the factory value)

Usage: ce probe [OPTIONS]

Options:
      --hook         Hook mode: read the JSON envelope on stdin (required)
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce settle

```text
PostToolUse leg: read the hook envelope on stdin; ask a daemon already running to re-measure the written file in the shared index (never starts one), and when this session's PreToolUse answered `ask` for the same tool call, record that the tool ran. Never speaks

Usage: ce settle [OPTIONS]

Options:
      --hook         Hook mode: read the JSON envelope on stdin (required)
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce prompt

```text
UserPromptSubmit leg: read the hook envelope on stdin; record the names the prompt asks to remove or avoid as fingerprints only (keys and counts, never text). Never speaks

Usage: ce prompt [OPTIONS]

Options:
      --hook         Hook mode: read the JSON envelope on stdin (required)
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce audit

```text
Stop audit: net LOC + duplicate blocks touching changed files + tombstone tier/budget + each cancel kind's tier and the budget + same-role advisory; blocks the stop only on a deny verdict past its budget, else says one summary line to the user (systemMessage)

Usage: ce audit [OPTIONS]

Options:
      --hook         Hook mode: read the JSON envelope on stdin (required)
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce health

```text
SessionStart health line + daemon warm-up

Usage: ce health [OPTIONS]

Options:
      --hook         Hook mode: read the JSON envelope on stdin (required)
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce precommit

```text
pre-commit gate: staged net LOC, touched duplicates and the tombstone and cancel classes over the staged set (exit 1 in deny mode when duplicates are touched, or when the tombstone class or a cancel kind at deny is past its budget). FAIL-OPEN: with no reachable ce-core, or a ce.toml it cannot read, it reports the skip and exits 0 — a CI-facing gate that passes on a missing core

Usage: ce precommit [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Repository root (default: current directory)

Options:
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce commitmsg

```text
commit-msg gate: `ce precommit` re-run with the message file git hands the hook as one more surface — a removed name argued away in the message is a tombstone site like one in a README (feed and reason name it COMMIT_EDITMSG:line). Wire it as .git/hooks/commit-msg running `ce commitmsg "$1"`; a PR body saved to a file is the same surface (a CI recipe, not a hook)

Usage: ce commitmsg [OPTIONS] <FILE> [ROOT]

Arguments:
  <FILE>  The message file (git's `$1`); its comment lines are ignored
  [ROOT]  Repository root (default: current directory)

Options:
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce mcp

```text
MCP server over stdio: the read-only report face of every judgment family, plus this machine's and this build's own diagnostics — none of the tools can write

Usage: ce mcp [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Project root the tools operate on (default: current directory)

Options:
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce eject

```text
Uninstall project state: .ce/, baseline, pins (dry-run default)

Usage: ce eject [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Project root to eject (default: current directory)

Options:
      --lang <LANG>  Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --yes          Actually remove (default: dry run naming every target)
      --core <CORE>  Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
  -h, --help         Print help
```

## ce update

```text
Check for a newer release (exit 0 current / 1 available / 2 unknown); --yes replaces ce and ce-core in place, verified against the release commit's own SHA256 pins — never a copy the plugin or cargo owns (those name their own update); with --yes: exit 0 updated or already current, 2 nothing placed

Usage: ce update [OPTIONS]

Options:
      --lang <LANG>      Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --yes              Download and place the verified binaries (default: report only)
      --core <CORE>      Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --installer        With --yes: also save the verified GUI installer to the temp dir and print its path (running it is your click)
      --format <FORMAT>  [default: console] [possible values: console, json]
  -h, --help             Print help
```

## ce setup

```text
Wire this machine's Claude Code to the plugin (register the marketplace at its `release` ref, install) and say whether this binary's directory is on PATH; the installers call it, AppImage / dmg users run it once; --unwire removes only what it added. Exit 0 wired (a marker that could not be written is said on the same line) or unwired · 5 already registered, kept and refreshed · 10 no Claude Code · 11 marketplace add failed · 12 install failed, or with --unwire a removal failed · 13 the elevated account is not the logged-in user (nothing done)

Usage: ce setup [OPTIONS]

Options:
      --lang <LANG>       Console language (wins over CE_LANG and the project's ce.toml `[ui] lang`) [possible values: en, zh]
      --unwire            Remove exactly what a previous `ce setup` added (keyed on its marker file); a registration you made yourself is never touched
      --core <CORE>       Path to the ce-core executable (default: CE_CORE_BIN, a ce-core beside this binary, then PATH) [default: ce-core]
      --marker-dir <DIR>  Directory holding the `claude-plugin-wired` marker (default: this binary's directory — the installer's $INSTDIR)
      --format <FORMAT>   [default: console] [possible values: console, json]
  -h, --help              Print help
```

