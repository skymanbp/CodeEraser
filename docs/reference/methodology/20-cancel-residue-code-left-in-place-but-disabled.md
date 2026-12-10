# Cancel residue — code left in place but disabled

[index](../methodology.md) · [← 19 Architecture analysis — layers, cuts, clusters, impact](19-architecture-analysis-layers-cuts-clusters-impact.md)

Booklet 14 reads the words a change leaves behind an erasure. This family reads the code. The
code was `A + B + C`, the person said "take C out", and the right result is `A + B`; what an
agent often writes instead keeps C and adds something that cancels it — `A + B + C − C`, C
commented out, C behind `if False:`, C overwritten before anyone reads it, C's function left as
an empty shell. Each of those is a change that turned live code off without deleting it, and
the result cannot be told apart from the one the instruction asked for only by running it. The
plan names the class `cancel` and the track that added it v2.36; the design booklet
([residue-track.md](../residue-track.md) §5) carries every per-language table row and the
reason for each reading, and this booklet derives the judgment. The split is ADR-008's: Rust
parses both sides of a file and sends one row of five integers per candidate,
`[kind, tokens, old, new, extra]`; the core decides which rows are sites, counts them per kind
and judges the budget over `cancel/1`, the family registered after `tombstone/2` since proto
10.2.0 ([mod.rs:1-12](../../../cli/src/cancel/mod.rs#L1),
[Cancel.hs:5-20](../../../core/app/CE/Cancel.hs#L5),
[Protocol.hs:122](../../../core/app/CE/Protocol.hs#L122)). Names, paths and text never cross
the wire; row index is identity, and the measuring side re-labels the sites it gets back into
`file:line` places ([wire.rs:1-7](../../../cli/src/cancel/wire.rs#L1)).

### 1. What a candidate is read from

Every kind reads a pair of whole texts, the before and the after of one file: the PreToolUse leg
has the file on disk and the text the write leaves, the Stop / precommit / commitmsg legs every
pair of the changeset. A fragment of a file is never a hook's input, so nothing here is judged
on a snippet (the replay's fragment reading is an upper bound, not a hook's reading).

Two facts are read once per pair and shared by every kind. The line diff is the
four-classification family's, `fourclass::changed`, so there is no second diff: a line the diff
maps unchanged is KEPT, a line only re-indented — equal to a removed line of the same hunk once
leading whitespace is trimmed, one to one in line order — is KEPT as well, because moving code
one level in or out is not writing it, and every other after line is ADDED
([delta.rs:1-10](../../../cli/src/cancel/delta.rs#L1)). And each line has a role: CODE when a
leaf token that starts on it lies outside every comment node and inert string, INERT when it is
non-blank and inside one. A line covered by an ERROR or MISSING node has no role, and a
candidate at, holding or under a parse error is not read and is counted `unparsed`: a tree the
parser recovered cannot say which part was code. A bounded diff gives no candidate either; it
is counted, never enforced on.

### 2. The five kinds

Each kind is one definition with its own reasons and its own near misses — the readings it
declines, each counted under a name so a replay can see what the definition passed over.

- **0 `commented`** — a run of after lines, blank lines skipped, each matching a CODE before
  line: either the diff kept the line and it turned INERT (wrapped in a comment, or — Python
  only — made a bare string statement), or a before line was removed and an after line added in
  the same hunk whose text, comment leader stripped and whitespace folded, equals it. The
  leader match is one to one and stays inside its hunk; a match in another hunk is counted
  `far` and is never a candidate. Markdown and HTML are not read: a documentation language's
  comments hold prose, not disabled code
  ([commented.rs:1-16](../../../cli/src/cancel/commented.rs#L1)).
- **1 `switched`** — kept code turned off. Either a literally false condition stands on an
  added line and governs at least one kept code line (false by the language's own truth rule:
  `0` is true in Lua, and Rust, Go and Java conditions are typed, so `false` is their only one),
  or a run the flow family judges `unreachable` holds a kept code line no before-side run held.
  A false the before side already carried is no switch (`guard_carried`). Where a call-shaped
  statement may be a macro that jumps — C, C++, Rust — a run is read only right after a jump
  statement, since flow cannot see a macro's jump (`run_indirect`)
  ([switched.rs:1-29](../../../cli/src/cancel/switched.rs#L1),
  [CancelShapes.hs:1-30](../../../core/app/CE/Lang/CancelShapes.hs#L1)).
- **2 `overridden`** — a later write took over an earlier one that stayed. Either a statement on
  a kept line became a `dead_store` in flow's judgment while an added line of the same unit
  writes the variable after it — unless the before side already said that value was not read
  (`store_unread`) — or, in the languages where a second definition silently replaces the first
  (Python, Lua, R; in the others it does not compile), a kept definition is followed in its own
  statement list by more undecorated definitions of the same key than before. A decorator may
  register rather than replace, so a decorated definition is not read (`decorated`); a
  definition used before it is replaced was not replaced unused (`redefined_used`)
  ([overridden.rs:1-15](../../../cli/src/cancel/overridden.rs#L1),
  [redefined.rs:1-23](../../../cli/src/cancel/redefined.rs#L1)).
- **3 `inverse`** — something added and taken back in one place. Either one `+` / `-` chain,
  flattened, adds and subtracts the same term (texts equal once whitespace is folded), or a
  statement is followed directly by its inverse — a pair of calls on one receiver from the
  table's inverse rows (`append` / `remove`, `push` / `pop`, …) or `+=` then `-=` of the same
  right side. A literal term has no identity (`literal_term`), a term with a call is two
  evaluations (`call_term`), an operand the language never evaluates is not read
  (`unevaluated`), a chain of the two halves alone is a way to write zero or NaN
  (`bare_difference`), and a partner that is not the next statement may be reading the state in
  between (`pair_apart`). Both ways count over the whole file: as many rows as the after file
  holds more such chains or pairs than the before file, placed first where a half stands on an
  added line, so a sum that moved with its function is not this change's writing.
  Multiplication and division are not read: `x * k / k` is not `x` in integers or floats
  ([inverse.rs:1-19](../../../cli/src/cancel/inverse.rs#L1),
  [undone.rs:1-15](../../../cli/src/cancel/undone.rs#L1)).
- **4 `shell`** — a unit kept its signature and lost what it did. Either its body became zero
  statements or one stub (an empty statement, a bare or empty-literal return, or a raise, per
  the language's stub rows) while it was neither before, or a parameter `n` read by the before
  body was renamed `_n` and is no longer read. Units, statements, parameters and reads are the
  flow lowering's — no second reader of any of them — and only named units are read: an
  anonymous unit's identity is an ordinal that moves when a closure is added before it. Units
  pair by key and container chain, byte-identical ones first, the rest in order only when as
  many remain on each side, else none (an `@overload` declaration inserted before a definition
  leaves the ordinal no reading). A body that became one returned constant is `const`; a
  constructor is not read, because its emptied body says the work moved into the declarations
  (`constructor`); a body with no statement whose comment says why it is empty is not read,
  unless that comment is the old body commented out (`explained`); a raise the before body
  already held is not a stub put in place of the body (`raiser_kept`); and a parameter row is no
  site where a contract the syntax shows fixes the signature — `impl Trait for`, `@Override`,
  `override` ([shell.rs:1-25](../../../cli/src/cancel/shell.rs#L1),
  [pairing.rs:1-11](../../../cli/src/cancel/pairing.rs#L1),
  [params.rs:1-8](../../../cli/src/cancel/params.rs#L1),
  [Lang/Cancel.hs:1-34](../../../core/app/CE/Lang/Cancel.hs#L1)).

The per-language rows — stub statements, fixed signatures, constructors, false literals,
guards, inverse pairs, the redefinition switch — live in each language document's `[cancel]`
table in the core's definition package, every row proven on its grammar by a unit leg. Kind 0
reads every judged language that has a grammar and is not a documentation language; kinds 1–4
read flow's judged languages.

### 3. The wire and the floors

A row's five columns mean what its kind fixes; the design booklet's §5 table gives every
column of every way. The core refuses by name a kind outside 0..4, a negative count, and a row
whose columns contradict its kind (`a switched row holds no kept line`, `an overridden row has
old = 1`, …) ([Cancel.hs:46-101](../../../core/app/CE/Cancel.hs#L46)). Which rows are sites is
one function ([Cost.hs:85-134](../../../core/app/CE/Cancel/Cost.hs#L85)):

    commented        ⇔  tokens ≥ commentedMinTokens  ∧  extra ≥ commentedMinLine
    switched         ⇔  old ≥ 1  ∧  tokens ≥ switchedMinTokens
    overridden       ⇔  old ≥ 1  ∧  new ≥ 1  ∧  (extra = 0  ∨  tokens ≥ shellMinTokens)
    inverse          ⇔  new ≥ 1  ∧  tokens ≥ inverseMinTokens
    shell parameter  ⇔  signature not fixed  ∧  tokens ≥ 1
    shell body       ⇔  tokens ≥ shellMinTokens

with `commentedMinTokens` = 4, `commentedMinLine` = 3, `switchedMinTokens` = 2,
`shellMinTokens` = 8, `inverseMinTokens` = 1 and `cancelRowCap` = 65536. The floors rest on the
synthetic cases; every false site the replays found was removed by a definition, none by moving
a floor. Over the cap the reply is a complete degraded one with an empty site table, neither
convicting nor clearing.

### 4. Tiers, and one budget compared by tier group

Each kind has its own tier: `[cancel.kinds]` names one kind, `[cancel] tier` sets every kind it
does not name, and an undeclared kind takes the core's factory tier. The tiers are `off`,
`observe`, `warn` and `deny`; `ask` is not offered, since a person asked about one commented-out
line has nothing the budget did not say. A kind that is `off` is not measured: no leg reads a
file for it, parses one or writes a line, and with every kind off a leg returns before it
reads anything ([config/cancel.rs:1-25](../../../cli/src/config/cancel.rs#L1),
[on.rs:1-5](../../../cli/src/cancel/on.rs#L1)).

The budget is one number for the class, the factory 0 unless declared, and the core compares it
per tier group: each kind's tier rides as knob `k + 1` beside the budget at knob 0, and the
reply carries three conditions ([Cancel.hs:103-109](../../../core/app/CE/Cancel.hs#L103)):

    over      ⇔  |sites|                         > budget
    overWarn  ⇔  |sites of kinds at warn or deny| > budget
    overDeny  ⇔  |sites of kinds at deny|         > budget

A deny kind refuses when `overDeny` holds, a warn or deny kind is said when `overWarn` holds,
and an observe kind's sites are only recorded — so a warn kind never helps a block. The class's
factory table is one table in the core, read by the measuring side off the definition package:
`commented` and `overridden` ship at `deny`, `switched`, `inverse` and `shell` ship `off`, the
budget 0 ([Factory.hs:43-58](../../../core/app/CE/Cancel/Factory.hs#L43)). The ways back are one
line each: `[cancel] tier = "off"` for the class, `[cancel.kinds] <kind> = "<tier>"` for one
kind. A project that declared `[cancel] budget = 0` under the old defaults reads
`FAIL (failed: knobs_digest)` on its first `ce check`, its spelling now the default, and
`CE_ACCEPT_FENCE=1 ce baseline .` re-pins it; a declared class tier leaves the fingerprint as
it was, because under a declared tier a kind's factory tier is no default leaf.

### 5. The legs, and where the class speaks

- **PreToolUse** measures the write's pair for the kinds that are on, judges over the daemon's
  core link and speaks one sentence per kind with sites — at `deny` for a deny kind when the
  core answers `overDeny`, else at `warn` when it answers `overWarn`; the write's line carries
  the hook's decision as `applied` ([guard/cancel.rs:1-16](../../../cli/src/guard/cancel.rs#L1)).
- **Stop / precommit / commitmsg** measure the changeset's pairs from the same git batch the
  tombstone leg reads and block when the deny group's sites exceed the budget over a whole
  measurement; the Stop's warn-group sentences and its summary of cancel sites go into the one
  line the Stop prints to the person, `systemMessage`, when it does not block
  ([audit/cancel.rs:1-15](../../../cli/src/audit/cancel.rs#L1),
  [Audit/Document.hs:111-125](../../../core/app/CE/Audit/Document.hs#L111),
  [Audit/Document.hs:241-258](../../../core/app/CE/Audit/Document.hs#L241)).
- **Flow shares one judgment with it.** Kinds 1 (u) and 2 (d) read flow's `unreachable` and
  `dead_store` findings and ask only whether the line was there before. In one hook call each
  side is judged by flow once, and the cancel leg reads that same judgment; where both classes
  would speak on one line, only cancel does — flow's sentence drops the findings on the lines
  cancel speaks for, and flow's feed line still records each of them
  ([flowed.rs:1-6](../../../cli/src/cancel/flowed.rs#L1),
  [guard/flow.rs:38-52](../../../cli/src/guard/flow.rs#L38)).

The sentences are the core's, both languages, one per kind, and each teaches the right edit:
delete the code instead of commenting it out; delete the code that can no longer run; delete
the first write or definition; delete both halves of the pair; delete the unit and its callers,
or keep its body ([Text/Guard.hs:25-29](../../../core/app/CE/Text/Guard.hs#L25),
[Text/Audit.hs:25-29](../../../core/app/CE/Text/Audit.hs#L25)). `ce doctor` shows the class on
one row, each kind that is on with its tier, or `off` when none is. The feed's `cancel` event and
object carry the rows, the first sites as `file:line kind`, the per-kind counts, `over`,
`overWarn`, `overDeny`, `tiers`, and `unparsed` / `degraded_pairs` / `flow_unread` when above
zero (`ce.observe/0.16.0`); because two kinds ship on, a repository with no `[cancel]` table
carries the object on every audit line.

### 6. The records, and what earned each factory value

The criterion was written before the readings: a kind ships `deny` only when its own record
holds at least one true site, at least 400 events and events with a strict false site at most
1 % of them; a kind with no true site, or with no independent reading under its final
definition, ships `off`. Only readings taken after a definition's last change count. Six public
repositories no definition was written from gave five holdout slices, each 400 first-parent
commits per repository (a shorter history gave fewer), every site arbitrated true or false, and each
false site became a definition with a synthetic case; a slice already read is re-read after a
fix only as a regression check ([FPR-RESIDUE.md](../../FPR-RESIDUE.md), section on
`cancel/1`):

| kind | record under the final definition | factory |
|---|---|---|
| 0 `commented` | 73 of 73 true, 8,647 events | `deny` |
| 1 `switched` | 0 sites, 6,214 events; its three true sites lie on the slice its fix was drawn from | `off` |
| 2 `overridden` | 1 of 1 true, 4,000 events, 0 false — a single true site | `deny` |
| 3 `inverse` | 0 sites, 2,000 events | `off` |
| 4 `shell` | no independent reading under the final definition (slices 4 and 5 each had a false site, each followed by a fix) | `off` |

`overridden` clears the criterion on one true site: the criterion compares false blocks per
event, 0 of 4,000, and the record says the site is one. The frozen record is
`contracts/eval/cancel-holdout-v1.json`; the gate `it/cancel_holdout_gate.rs` recomputes every
total and every row of the table from it, and `it/residue_factory_gate.rs` recomputes each
kind's factory tier by the criterion and compares it with the core's table, so flipping one
ruling in a copy of the record flips the gate.

### 7. Deliberately not read

- **Haskell.** Kinds 1–4 read flow's lowering, and flow lowers no Haskell, so an `undefined` stub
  is not read; a second unit reader would break the one-reader rule.
- **Fragments.** No hook reads a part of a file; the instrument's fragment reading is an upper
  bound only.
- **Anonymous units, constructors, decorated definitions, explained empty bodies** — §2 says
  why for each; every one is a counted near miss, not a silent drop.
- **C has no raise statement, and Go, Lua and R show no override contract in their syntax**: a
  stub kind or a fixed-signature reading is missing there by the grammar, not by choice.
- **Products and quotients** (§2, kind 3).

### 8. Gates

The core's battery checks each kind's floor against its truth table, a mixed request's sites
and per-kind counts, the budget boundary and its absence, the tier groups, the degraded face and
every refusal by name ([CancelProps.hs:5-8](../../../core/test/CancelProps.hs#L5)). The
synthetic exam `contracts/eval/residue-cases-v1.json` holds 131 cases, the cancel ones each
with the sites it must and must not give, judged by `it/residue_cases.rs`; the hook legs end to
end are `it/cancel_hooks.rs`; the records' gates are named in §6.
