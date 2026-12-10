# The CodeEraser GUI — <!--ce:count:screens#word-->eleven<!--/ce--> screens over one document set (reference)

> Status: shipped. <!--ce:count:screens#Word-->Eleven<!--/ce--> screens
> today, added a few per release since v0.7.3 (the per-screen history
> is in CHANGELOG.md). The implementation answers to this file;
> divergence is a defect in one of the two. The screens live in
> `gui/ui/*.js`, the Tauri backend in `gui/src-tauri/src/commands.rs`,
> `commands_query.rs` and `commands_flow.rs` — a separate cargo
> workspace from the CLI, with its own CI legs.

## The one rule

Every screen renders a **report document** — the same JSON object the
CLI prints under `--format json` and the MCP server returns — through
`codeeraser::faces`, the single adapter layer both machine surfaces
consume. The GUI performs **no second measurement and no judgment of
its own**: every verdict on screen was judged in the Haskell core,
every number measured in the `codeeraser` crate, and what remains
here is layout geometry, color, and words. There is no framework and
no build step in the webview (user ruling: judgment zero-leak into
JS). Every option that changes a document reaches the screen as a
parameter of the same `faces` function the CLI and the MCP tool call
(the CLI-only flags are listed by name in `cli/src/faces/exempt.rs`);
the one write past the faces road is Erase Apply (below).

Two consequences worth naming:

- **The GUI cannot disagree with the CLI.** A count on a screen and
  the same count in a terminal report came off one document. When
  they differ, one of the two renderers has a defect — the number
  itself has one home.
- **A schema is the contract.** Screens read documents by their
  `ce.*-report` schema ids; report JSON is never translated
  (`cli/src/i18n.rs` charter), so the language toggle swaps this
  face's own word tables (`gui/ui/i18n.js`, en/zh key-for-key, gated
  by `cli/tests/gui/i18n_gate.js`) and never touches the data.

## The <!--ce:count:screens#word-->eleven<!--/ce--> screens

| tab | document | what it shows |
|---|---|---|
| **Structure** | `ce.structure-report` | the tree-scale judgment as a treemap and a tree lens (two views over one report); per-directory findings ride the alarm ramp, and the split advisory is opt-in per scan. The score is captioned **structure score** — see the note below |
| **Score** | `ce.check-report` | hero score over the effective scale, captioned **check score**, the seven verdict axes, each its own share per 1000 lines — an axis whose effective weight is 0 (the document's `weights`; the `unreferenced` axis unless `[score.weights] deadcode` names it) carries the console's `(off)` mark, its share shown and not charged (a **days** box sets the churn window, empty = the churn tables stay empty, as `ce check --days` does), the lines the findings are on (E of L, printed from the document's `extent.tenths`: E times ten, rounded half up; an integer, at most ten times `lines`), the ratchet's four registers (a fifth, `dropped`, when the provenance table rode — the committed rows an exclusion explains), the named failures, `dead_added` with the console's hint (how many roots, and that `ce deadcode --check` lists them) — the FAIL/pass vocabulary stays machine-English, exactly like the CLI's exit-code face |
| **Erase** | `ce.erase-plan` + a rendered diff | the deterministic two-phase eraser's face: preview **is** the plan (eraseable rows with provenance, advisories with named reasons, the unified diff rendered from the hashed plan); Apply stays hidden until a preview exists; **Audit log** lists `.ce/erase-log.ndjson` (`ce.erase-trail-report`) — the same records `ce erase --log` prints, refused lines named by number |
| **Trend** | `ce.trend-report` | score points over mainline history plus the core's trend judgment; a point's axis row prints each axis's own share under the same names as the score screen, unmarked — a point records its shares, not which axes counted under its commit's `ce.toml`; "measure more" batches uncached commits so a cold cache fills at the reader's pace |
| **Candidates** | `ce.join-report` + `ce.dedup-report` | the deletion-candidate browser: three-signal file pairs, unit pairs and clone blocks in document order; a file pair also counts its near-miss (T3) pairs and a unit pair names its family, `t1t2` with the token count or `t3` with the tree edit distance over the two node counts (0.4.0) — no ranking is derived here, and the per-row bar is geometry over a printed number |
| **Graph** | `ce.graph-screen` = `ce.graph-canvas` + `ce.deadcode-report` off one judgment | the reference graph as a drawn map, file tier only; the layout is deterministic (the same document draws the same picture), node radius is degree. A file the project's `[deadcode] block` blocks, root or dependent, is filled on the alarm ramp; every other unreferenced file is drawn hollow; a root's ring is solid and a dependent's dashed either way, and one quiet legend row in the aside says which is which whenever a file is listed; cycle members ride the ramp. The aside's root view counts the unreferenced roots and the files that fall with them, a row per state that has an unreferenced file when a comparison point rode, and one gate row (nothing declared: listed, not blocked; declared and answered: which states block and how many files do; declared and unanswered: the console's remedy). Selecting a file gives its verdict code and reason, its state, a marked row when it blocks, for a root the files that fall with it (the first twelve, then how many more), for a dependent its roots as links that select them — selecting either marks the other side's rings in the focus colour. The `deadcode` half of the reply is the document `ce deadcode --format json` prints for the same tree (the screen judges on the deadcode face's wire and sends its request). Selecting a file also lists its **unmentioned declarations** — the symbol-level advisory of the deadcode report (6.2.0), line, name and the core's code word — and the aside's root view carries the whole-tree census by code plus the two states the rows cannot show (the producer's cut, the core's drop). Both halves arrive in one reply off ONE judgment — one refreshed index, one wire, one core reply — so the rows a file lists describe the tree the map draws (the screen used to run the deadcode report a second time and join the two by file path); the join here is a rendering join on the file path the two documents share, never a verdict, and the advisory keeps its one home in the report |
| **Similar** | `ce.similar-report` | the same-role advisor's face: a unit at `file:line`, a unit by key (`name/arity`, the **unit** box) or a free text, the candidates in the order the core answered over `similar/1` with its same-role bit and the six-channel evidence row (`N P C D S L` = distinct shared name / shape / callee / doc / structure / literal terms); **widen** adds the in-repo PPMI associative view, its rows tagged. Rendering only: no ranking and no conjunction happen in the webview, and a core without the family shows the document's named degraded posture with a null role column — never a verdict of the screen's own |
| **Query** | `ce.query-report` / `ce.rules-report` | the code-query family's face: a question in CE Datalog typed into the box, answered by the core's `query/1` as one table per goal under its own column names, every value labelled back to a path or a name, the derivation rows under an answer when **why** is on (an assertion's always); **Rules** judges the project's rules file the way `ce rules` does, each assertion with its verdict and witnesses; the **file** box names another rules file for both, as `--file` does; **Prelude** shows the built-in prelude and the program the core renders from `[rules.pack]` (`ce.query-prelude`, the text `ce query --prelude` prints). Rendering only: a program error shows at its `line:column`, and a core without the family shows the document's named degraded posture |
| **Reports** | the remaining families | the diagnostics hub: each family's document rendered generically — counts and name lists as chips (a scan's `failed` conditions among them), row arrays as tables — adding zero interpretation (dedup carries its **min tokens** / **min distinct** thresholds and clone its **units** switch, the document `ce clone --units` prints; churn sits here too, with the shared days box); a family whose document is more than flat rows registers its own renderer. `flow` (`ce.flow-report`) does: the counts as chips, four kind chips that narrow the findings table by asking again — the shown kinds travel as the family's `kind`, as `--kind` does, so the document lists them and the counts stay whole (no kind shown lists nothing and asks nothing) — each finding with its lines, variable and judged / advisory mark, the unjudged units with their reasons; `ce.merge-report` nests (a group carries its members, a parameter every member's text at it), so the merge family registers its own renderer (hub_merge.js): the counts and the groups not sent as chips, then a card per group with its members and a parameter table — a row per parameter, a column per member, each text cut on screen with the whole of it in the cell's title; `ce.arch-report` nests (a cut carries its file references, a cluster its files), so the arch family registers its own renderer (hub_arch.js) that still leads with the counts as chips, and an `impact` path box whose comma-separated paths travel as the family's path list |
| **Doctor** | `ce.doctor-report` | this machine's state: ce-core handshake, guard tier, index freshness, daemon, degraded-run counter, and a row per guard class the hooks judge — `guard` (`[guard] mode`), `flow` (`[flow] tier`), `tombstone` (`[tombstone] tier`), `cancel` (`[cancel] tier`, shown as each kind that is on with its tier, `off` when none is) — with its tier (0.4.0; the tombstone and cancel rows read the core's factory table and say `unknown` when the package does not read), and whether the definition package reads (0.5.0: a core can shake hands and still not answer `tables/1`, and every measurement gates on the package) — probed without starting the daemon or rebuilding the index, so the diagnostic reports a state it did not create. A `parked daemon workers` row appears only when the count is non-zero (0.3.0): client conversations the deadline gave up on that have not returned — the read is cancelled at the deadline, so only a connect the kernel still holds can sit here |
| **Update** | `ce.update-report` | this build against the latest release: the release index's newest tag, that tag's committed SHA256 pins (`plugin/bin/manifest.env` as the release commit wrote it), the install kind read off the binary's own location, and the one action it allows — codes on the wire, words in this face's tables. "Update now" appears only where the library would place anything (a copy placed by hand, or the installer bundle's sidecars) and re-measures before it acts; a copy the plugin or cargo owns names its own command instead. The optional installer box saves the verified GUI installer and shows its path — running it stays the reader's click |

Two screens show a number out of 1000 and they are **not** the same
measure: `ce structure` scores tree-scale entropy, `ce check` the gate's
own seven axes plus the ratchet and the floor. The same repository
scores differently on each, usually by a wide margin, and neither is
"the" score. The console has always named which is which, so both
screens carry the console's own words in both languages rather than
inventing a third vocabulary, and the homepage says the same beside
its screenshot — naming them is the fix; they cannot be reconciled.

## How a screen runs

The root field in the header names the tree every screen judges: type
a path, or press the folder button beside it for the OS folder picker
(`tauri-plugin-dialog`, granted `dialog:allow-open` and nothing else —
the one dialog the shell opens). A picked path lands in the same field
and goes through the same change handler as a typed one, so it is
remembered across launches and echoed where it anchored; cancelling
the dialog changes nothing.

Every judgment button drives one Tauri command, and every root-scoped
judgment command is the same shape: anchor the root
(`codeeraser::root::project_root` — the GUI re-roots to the enclosing
project and says so), resolve the core once (`faces::core`, the one
resolution the MCP adapters read too — the CLI's own chain:
`CE_CORE_BIN` → a `ce-core` sibling of the executable → PATH; the
installers stage ce-core as exactly that sibling), run the library
closure off the async runtime, and bracket it with `ce-task` events
that the status bar renders. A missing core fails loudly by name,
same as the CLI. Three commands sit outside that shape by design:
`doctor_report` runs unbracketed (the face a reader reaches for when
the event plumbing may itself be broken), and the Update
screen's `update_check` / `update_apply` take no root and resolve no
core at all — the question they ask is about this build, not the
opened project.

The erase preview rides the `faces::erase` road the CLI and the MCP
tool take: the face plans, renders the diff from the same bytes the
plan pinned, and hands the diff to the preview beside the core's
document — one measurement. Apply rides the same road: **the
`faces::erase` call the CLI's `--apply` makes**, with the mutation
handed in as the same closure (the face plans afresh, never a plan
carried over from the webview) — one implementation, two faces, with
the contract preconditions checked in order (git repo whose toplevel
equals the root, clean worktree, unchanged targets) and every refusal
surfacing by name. The command answers the erase document of the plan
it applied — the one `ce erase --apply --format json` prints — and the
screen reads the count off its `counts.eraseable` (apply erases every
eraseable row of that plan or refuses whole). The full contract is
[erase.md](erase.md).

## What the GUI will not do

- **No LLM anywhere.** Nothing on any screen asks a model anything.
- **No baseline writes.** There is no accept-baseline button; the
  ratchet is moved at the CLI (`CE_ACCEPT_BASELINE=1 ce baseline`)
  where the named re-establish discipline lives.
- **No config writes.** `ce.toml` is edited by its owner, not by a
  settings panel.
- **One write verb on user files.** Erase Apply is the single command
  that touches user files, and it acts only on the plan the reader
  just previewed, behind the preconditions above. Update Apply is the
  other write, and it never reaches the project: it replaces `ce` and
  `ce-core` beside the app, only after both SHA256 pins verified, and
  refuses a copy another package manager owns.

## Getting it

The release installers (NSIS `setup.exe` / AppImage / dmg) — one per
target, <!--ce:count:installers#word-->five<!--/ce--> since v1.7.0 — bundle the GUI with `ce` and `ce-core` as
sidecars: one install is the whole product. The Windows installer also
runs `ce setup`, which detects Claude Code and wires the plugin (the
marketplace at its
`release` ref, the plugin, the uninstaller's marker); AppImage and
dmg users run `ce setup` once. Building from source: `cargo build` in
`gui/src-tauri/` (its own workspace — building the CLI does not
build it, which is why CI carries dedicated GUI legs: build, clippy,
fmt, the three webview gates `lens_invariant.js` / `i18n_gate.js` /
`hub_projection.js` — the last pins that the diagnostics hub's
five-column projection keeps the advisory row's symbol (K44) — and
`installer_wiring.js`, which pins the Claude Code wiring above
against renames and moves, and that the installer renames a held
`ce` / `ce-core` aside before it copies the new ones).
