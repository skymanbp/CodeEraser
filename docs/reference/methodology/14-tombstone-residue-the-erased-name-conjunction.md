# Tombstone residue — the erased-name conjunction

[index](../methodology.md) · [← 13 Unmentioned-declaration advisory — the mention veto](13-unmentioned-declaration-advisory.md) · [→ 15 Same-role advisor — sparse retrieval and in-repo association](15-same-role-advisor-sparse-retrieval-and-in-repo-association.md)

Every family before this one reads a tree. This one reads a **change**: the pairs
`(before, after)` one edit, one session or one commit wrote, and asks whether a name the
change removed survives in the same change as its own absence — a heading
`Tomato and Egg (no Dongpo Pork)`, an identifier `cook_without_dongpo`, a sentence
`braise_dongpo_pork is no longer needed`. The database tombstone — the marker a deleted
record leaves in its place — gives the class its name
([mod.rs:1-7](../../../cli/src/tombstone/mod.rs#L1)). The plan calls it the third rule
class, the v2.26 T track, and admits it on the same terms as the other two: no default
tier above observe until the FPR ledger argues one
([DEVELOPMENT_PLAN.md:103](../../DEVELOPMENT_PLAN.md#L103),
[DEVELOPMENT_PLAN.md:125](../../DEVELOPMENT_PLAN.md#L125)) — the ledger argued it, and since
plan v2.36 step 7 the class ships at `deny` with budget 0 (§7, §9). The split is ADR-008's, fifth
instalment: Rust measures five integers per candidate surface — its kind, the
retrospective marks in it, the names it binds, the negations near them and where those names
come from — and Haskell decides which rows are sites and whether the changeset is over its
budget
([wire.rs:39-45](../../../cli/src/tombstone/wire.rs#L39),
[Cost.hs:59-91](../../../core/app/CE/Tombstone/Cost.hs#L59)). Names never cross the wire and
`tombstone/2` carries integers alone, row index is identity; the paths of the sites shown reach
the core only as references in the guard / audit speech documents (plan v2.33 W7, §7); every
number lands in the observe feed beside the
judgment it received ([mod.rs:16-28](../../../cli/src/tombstone/mod.rs#L16)).

### 1. The changeset — what one leg hands the measurement

A changeset is a list of pairs `(rel, before, after, lang)`; an absent side is the empty
text ([mod.rs:55-62](../../../cli/src/tombstone/mod.rs#L55)). Three legs build one:

- **PreToolUse** — this Write/Edit's on-disk pair, the applied text the budget rule already
  computes, for a judged language inside the config's walk
  ([guard/tombstone.rs:42-70](../../../cli/src/guard/tombstone.rs#L42)). It is the only leg
  that sees one file at a time, so it carries the session with it (§7).
- **Stop** — the working tree against `HEAD`, plus the audit's untracked files: a name that
  moved into a brand-new file is alive, and a new CHANGELOG is a changelog. Pairs outside the
  config's walk scope are dropped before any text is read — an excluded path is nobody's, as
  the guard leg reads it
  ([audit/tombstone.rs:1-7](../../../cli/src/audit/tombstone.rs#L1),
  [audit/tombstone.rs:164-187](../../../cli/src/audit/tombstone.rs#L164)); since plan v2.29 step 6
  that one batch also feeds the Stop audit's `similar` leg, and since plan v2.31 step 5 its
  `flow` leg, so the three text legs read the changed pairs once.
- **precommit / commitmsg** — the index against `HEAD`, what the commit will hold; `ce
  commitmsg` adds the message as an after-only SURFACE named `COMMIT_EDITMSG` — its subject
  line is a label, its sentences are prose, but it declares no name and keeps none alive, so R
  stays the staged pairs' own (a message item `- X is no longer needed` must not keep `X`
  alive) — its comment lines blanked in place so a site's line is the file's own
  ([audit/tombstone.rs:28-30](../../../cli/src/audit/tombstone.rs#L28),
  [audit/tombstone.rs:211-224](../../../cli/src/audit/tombstone.rs#L211),
  [commitmsg.rs:107-132](../../../cli/src/audit/commitmsg.rs#L107)).

Every git side comes through ONE `cat-file --batch` process — its reply read as a stream, so
an over-cap blob is skipped and never held — and the working tree through one bounded read: a
blob that is missing, binary or past `READ_CAP` drops its pair, pairs past `PAIR_CAP` are
never read, and every unread pair is counted back to the caller, because a leg that enforces
must know whether its changeset was whole (§7)
([texts.rs:1-8](../../../cli/src/tombstone/texts.rs#L1),
[texts.rs:15-24](../../../cli/src/tombstone/texts.rs#L15)). The FPR replay walks a whole
history through this same door (§9).

Two surfaces of the after side are read, and only what the change ADDED — both take the
added-line set off the four-classification's own line diff, so a paragraph that already
existed is never re-judged. The diff's own `degraded` bit travels with the set: past the
diff's caps every trimmed line counts as added, so such a pair is measured, counted as
degraded, and never enforced on (§7)
([surfaces.rs:1-7](../../../cli/src/tombstone/surfaces.rs#L1),
[surfaces.rs:55-64](../../../cli/src/tombstone/surfaces.rs#L55)):

- **S⁺, the naming surface** — headings this change added (Markdown), unit names the after
  side declares and the before side did not (code, and an HTML page's `id` elements, its units), the stem of a brand-new file
  ([surfaces.rs:74-94](../../../cli/src/tombstone/surfaces.rs#L74)).
- **P⁺, the prose surface** — the SENTENCES this change wrote into every comment, docstring
  and paragraph segment docdup extracts: the boundaries are cut in the whole segment's text
  and a sentence is kept when an added line is among its lines (so an unchanged line between
  two added lines keeps them two sentences), read raw
  (no mask: the name a paragraph mentions sits in backticks, and masking the span would hide
  exactly the mention the conjunction needs) and with no admission floor — a one-line `X is
  no longer needed` is a whole tombstone. Fenced and indented code never become segments, so
  an example's `(no X)` stays an example
  ([surfaces.rs:9-12](../../../cli/src/tombstone/surfaces.rs#L9),
  [surfaces.rs:144-160](../../../cli/src/tombstone/surfaces.rs#L144)).

### 2. R — the names a change erased

A NAME is a spelling a **structural position** of a text declares — a code line's identifier
outside every comment segment and every literal, a declared unit's name, a Markdown heading
as rendered, a list item's lead. An inline code span only MENTIONS: it keeps a name alive and
declares none — the third self-replay round said why, when a 5,000-character narrative line
rewritten in place dropped its own spans and re-mentioned them, and nothing had been removed
([marked.rs:1-9](../../../cli/src/tombstone/marked.rs#L1),
[marked.rs:36-42](../../../cli/src/tombstone/marked.rs#L36),
[marked.rs:82-87](../../../cli/src/tombstone/marked.rs#L82)). Literals are blanked to
spaces before the identifiers are read: the fifth round had bound `independent` out of a
caveat message and `linux` out of a cfg string
([marked.rs:69-74](../../../cli/src/tombstone/marked.rs#L69), [opaque.rs:1-14](../../../cli/src/scan/opaque.rs#L1)).

Each marked text offers every **window** of 1..=`join_max` adjacent words — the word cut
lower-cases ASCII, splits at `_`, `-`, any non-alphanumeric and a camel rise, and keeps a
non-ASCII run whole — plus each run wider than a window, so `braise_dongpo_pork` names
`dongpo_pork` too, which is what `(no Dongpo Pork)` binds
([frames.rs:10-13](../../../cli/src/tombstone/frames.rs#L10),
[frames.rs:144-150](../../../cli/src/tombstone/frames.rs#L144),
[names.rs:54-68](../../../cli/src/tombstone/names.rs#L54)). A spelling is keyed by its
canonical form — words `_`-joined — through the dedup family's fnv1a, so `DongpoPork`,
`dongpo_pork` and `Dongpo Pork` are one name, and keys are all the hub compares and all the
feed stores ([names.rs:43-52](../../../cli/src/tombstone/names.rs#L43)).

The **name floor** admits a spelling that has a letter, is at least `min_ascii_name`
characters (`min_wide_name` for a CJK one — `ab` is a preposition, not a name), has no word
of the instrument's own vocabulary among its words (a frame, an absence word, a function
word, a word of a retrospective mark) nor of the repository's own `[tombstone] terms`, and is
not made of reserved words alone — `user_data` is a name, `data` is not; the reserved words
are every judged code language's, C / C++, Java, Lua and R included since `TOMBSTONE_REV` 2
(v2.35), so `final`, `local` or `typedef` alone is syntax
([names.rs:83-99](../../../cli/src/tombstone/names.rs#L83),
[Prose.hs:88-93](../../../core/app/CE/Lang/Common/Prose.hs#L88),
[vocab.rs:45-57](../../../cli/src/tombstone/vocab.rs#L45)). A text that is an absence word
WHOLE (`NotFound`, `no_std`) spells no name at all: its `found` half must not enter R just
because the word is compound ([names.rs:127-131](../../../cli/src/tombstone/names.rs#L127),
[Prose.hs:9-16](../../../core/app/CE/Lang/Common/Prose.hs#L9)).

ERASED means: a name of some before side that SURVIVES on no after side. A name survives in
every marked text this change did not add — a code span included — and in a structural one
it did add, outside the slots an absence frame binds there; a mention this change wrote into
prose or a code span is not survival, because that is where residue is written
([names.rs:11-16](../../../cli/src/tombstone/names.rs#L11),
[names.rs:150-161](../../../cli/src/tombstone/names.rs#L150)). So a name moved to another
changed file is alive, and a name that only recurs inside `(no X)` is erased
([names.rs:186-208](../../../cli/src/tombstone/names.rs#L186)):

    R = ⋃ᵢ names(beforeᵢ)  \  ⋃ᵢ alive(afterᵢ, addedᵢ)          (compared as keys)

**A second source: instructions** (plan v2.36 steps 2–4). R is what the change itself erased;
since `tombstone/2` a row may also bind a name the person asked for by instruction — "remove
X", "don't mention X". The UserPromptSubmit hook, `ce prompt --hook`, reads the prompt inside
its own process and writes fingerprints only — keys, kind and shape masks, char counts — on an
`instruct` line of the feed; `ce commitmsg` reads the message's subject line the same way, for
its own run; `ce precommit` has no instruction source
([instruct.rs:1-29](../../../cli/src/tombstone/instruct.rs#L1),
[audit/instruct.rs:1-8](../../../cli/src/audit/instruct.rs#L1)). The frames, slots and admission
of that reading are the design booklet's §4.2 ([residue-track.md](../residue-track.md)); this
class takes three limits from it, each a value of the core's package, so a record and not a
release moves it. An instruction binds the prompt that gave it and the next
`instruct_live_prompts` = 2, its age counted in `instruct` lines, one per prompt while a key is
live ([live.rs:1-15](../../../cli/src/tombstone/instruct/live.rs#L1)); a name admitted on length
alone is recorded and binds nothing (`instruct_bind_shapes` = 7: quoted spans, identifier runs
and declared phrases bind); and a prose row needs a second piece of evidence beside the name, a
mark or a negation within `neg_reach` = 2 words with no clause break between
([Prose.hs:154-163](../../../core/app/CE/Lang/Common/Prose.hs#L154)). A fourth limit is the
tier: a site only an instruction made is said at warn at most (§7). `[tombstone] instructions =
false` reads nothing and binds nothing.

### 3. The label rule — absence frames

A label fires when an absence frame in it binds an erased name. The frames are four tables —
English prefixes (`no`, `not`, `non`, `without`, `sans`, `minus`), English suffixes (`free`,
`less`, `removed`, `dropped`, `gone`), and the Chinese forms, read inside one run
(`无东坡肉`) or as a word before an ASCII name (`无cache`)
([Prose.hs:43-61](../../../core/app/CE/Lang/Common/Prose.hs#L43)). A prefix binds the
1..=`join_max` words after it (`no more` counts as one prefix), a suffix the words before it,
a Chinese form the rest of its own run; the candidates are spellings, the hub keys them and
asks the erased set — a candidate that names nothing erased is nothing
([frames.rs:188-219](../../../cli/src/tombstone/frames.rs#L188),
[frames.rs:231-241](../../../cli/src/tombstone/frames.rs#L231)). A frame inside a bracket
pair is kind 0, `bracketed`; a bare one is kind 1 — the two label kinds the wire carries and
the feed names ([frames.rs:222-229](../../../cli/src/tombstone/frames.rs#L222),
[mod.rs:64-71](../../../cli/src/tombstone/mod.rs#L64)). The label row's `names` is how many
DISTINCT names the bound candidates spell — a name written twice is one name — among those
known: erased by this changeset, or by an earlier edit of the session
([candidates.rs:64-84](../../../cli/src/tombstone/candidates.rs#L64)).

The frame reading is **symmetric**: the name side and the survival side read a text through
the same door, so a window an absence frame binds is neither erased nor alive —
`fn no_return_chars` declares nothing named `return_chars` on either side of a change. The
second self-replay round found the asymmetric form: a moved `def test_header_no_return_chars`
read as "removed `return_chars` and wrote it back", the whole source of the requests corpus's
two false sites ([names.rs:105-125](../../../cli/src/tombstone/names.rs#L105),
[FPR-TOMBSTONE.md:27](../../FPR-TOMBSTONE.md#L27)).

### 4. The prose conjunction — per sentence

A prose segment is cut into sentences — after `.`, `!`, `?`, `;` when whitespace or the end
follows (so `ce.toml` and `a.rs` stay whole) and after any full-width `。！？；` — in its
WHOLE text, and the conjunction is read per sentence this change touched: the fourth
self-replay round had bound a name mentioned 3,000 characters away from its mark on one
5,000-character line ([frames.rs:243-267](../../../cli/src/tombstone/frames.rs#L243),
[surfaces.rs:163-196](../../../cli/src/tombstone/surfaces.rs#L163)). The segment's text is its
lines joined, and since `TOMBSTONE_REV` 3 (plan v2.36 step 4 follow-up) a comment or docstring
line enters it without its comment leader — the language's `[scan]` `comment_leaders` rows
(line tokens, block openers and closers, an inner `*`), read by one function
([leader.rs:35-56](../../../cli/src/scan/leader.rs#L35)) — so a sentence folded over comment
lines reads as written; before it, `used /// to` carried no mark and the `!` of every `//!`
leader ended a sentence at each line. Each sentence yields
one row when it carries a retrospective mark or an erased name at all: `marks` counts every
English phrase of the mark table at word boundaries (`previously` must not match inside
`previously_seen`) and every Chinese one by substring, overlapping phrases both counting — the
number is the floor's input, not a tally; `names` counts the known names it spells — every
window and every wide erased name it contains as a substring (a Chinese sentence is one
word), once per key across both scripts
([frames.rs:269-296](../../../cli/src/tombstone/frames.rs#L269),
[Prose.hs:62-72](../../../core/app/CE/Lang/Common/Prose.hs#L62),
[names.rs:70-81](../../../cli/src/tombstone/names.rs#L70),
[names.rs:175-183](../../../cli/src/tombstone/names.rs#L175),
[candidates.rs:85-103](../../../cli/src/tombstone/candidates.rs#L85)). Which of those rows is a site is
not decided here: a mark alone is a sentence about something else, a name alone is a mention
or a migration guide, and the conjunction that makes a tombstone is the core's (§6).

### 5. Exemptions — the changelog role, three witnesses and a declaration

A document whose JOB is to narrate change — a changelog, release notes, a migration guide, a
decision record — is exempt as a whole, and every exemption is counted where the reader can
see it (the docdup ledger discipline: never silent). Only Markdown can hold the role: a code
file narrates nothing by job ([role.rs:1-16](../../../cli/src/tombstone/role.rs#L1)). Four
witnesses, the first that answers deciding
([mod.rs:156-213](../../../cli/src/tombstone/mod.rs#L156)); none of them reads a commit
message, which is a surface and no file ([candidates.rs:165-198](../../../cli/src/tombstone/candidates.rs#L165)):

| witness | reads | exempts | feed `why` |
|---|---|---|---|
| **declared** | `[tombstone] ledger`, the exclude list's dialect, compiled once per run | the file, whatever its language | `declared` ([policy.rs:1-6](../../../cli/src/tombstone/policy.rs#L1), [policy.rs:37-42](../../../cli/src/tombstone/policy.rs#L37)) |
| **path** | the stem (`changelog`, `news`, `history`, `migration`, `upgrading`, …, `adr-*`) or a directory on the path (`adr`, `decisions`, `releases`, …) | the file | `path` ([role.rs:47-102](../../../cli/src/tombstone/role.rs#L47)) |
| **ledger** | the SHAPE: at least three headings, at least half of the level-2/3 ones version-indexed — a word the segment witness's reader takes for a version (exactly three numeric parts, or two behind `v`), an ISO date, `Unreleased` / `未发布`; since `TOMBSTONE_REV` 2 a section number (`### 4.1`) is none, where "digits . digits anywhere" had read a numbered design booklet as a ledger | the file | `ledger` ([role.rs:104-148](../../../cli/src/tombstone/role.rs#L104)) |
| **segment** | the segment around a candidate row — the `>` quote run when the line is quoted (a banner is one run), else the section body from the nearest heading at or above down to the next heading of any level, its own quoted rows left out (a quote run is a segment by itself and lends the prose around it no tokens) — and its distinct ledger tokens | that segment only, counted once per segment | `segment` ([role.rs:177-202](../../../cli/src/tombstone/role.rs#L177), [candidates.rs:165-198](../../../cli/src/tombstone/candidates.rs#L165)) |

The third witness exists because a file-level answer had to get one of two things wrong: the
plan book's banner is a ledger and its §4 is a norm. Its threshold is `SEGMENT_TOKENS` = 3
distinct ledger tokens — an exactly three-part semver (four parts are an address, not a
release) or a `v`-prefixed two-part one (the `v` dropped from the key, so one version spelled
both ways is one token), an ISO date, a 7–40 hex commit
carrying both a digit and a letter; `§4.2`, `0.57`, a `file:102-103` span and a run number are
none of these. Three is where a list becomes a ledger — the floor `ledger_shape` already
applies to headings — and the replay that set it left a window of [1, 33]: every true
positive's segment carried 0 tokens and the three in-between sites' segments 33, 75 and 77
(§9; [role.rs:166-173](../../../cli/src/tombstone/role.rs#L166),
[role.rs:245-281](../../../cli/src/tombstone/role.rs#L245)). `[tombstone] ledger` is the
backstop the 2026-09-04 ruling gave the witness — ledger-like files no witness reads, named
by the repository itself — and `[tombstone] terms` is the same table's vocabulary key: words
that never spell a name, whole or as a word of a compound
([config/tombstone.rs:1-18](../../../cli/src/config/tombstone.rs#L1),
[ce-toml.md:93-100](../ce-toml.md#L93)). An exemption enters the feed only when the changeset
erased something (a file by role or declaration) or when it suppressed a row (a segment): an
exemption that suppressed nothing is nothing to see
([mod.rs:122-147](../../../cli/src/tombstone/mod.rs#L122)).

### 6. The wire — `tombstone/2`, and what Haskell judges

Rust sends one row per candidate surface, `[kind, marks, names, negs, source]`, in measurement
order. `negs` counts the negations within two words of a bound name; `source` is a bit mask of
where the bound names come from — 1 an erasure in this changeset, 2 an erasure earlier in the
session, 4 a remove instruction, 8 an avoid instruction — and `names` is 0 exactly when
`source` is 0. A request whose rows are three wide, `[kind, marks, names]` (`tombstone/1`'s
shape, before plan v2.36 step 3), is still read and answered as before; mixed widths, a mask
out of 0..15 or a disagreement between `names` and `source` are refused by name. The rows go
with the budget as knob `0` — declared, or the factory 0, so every leg sends one; row index is
identity on the wire, and this side re-labels the indices it gets back into `file:line kind`
places ([wire.rs:1-8](../../../cli/src/tombstone/wire.rs#L1),
[wire.rs:42-59](../../../cli/src/tombstone/wire.rs#L42)). A core that does not offer the
capability — every core before 6.6.0 — is healthy and answers nothing here, a named
non-judgment like a degraded reply, a site table that is not an ascending subsequence of the
rows sent, counts that do not add up to it, or an `over` that is no boolean: no failure, and
no malformed reply, is ever read as "no sites" or "not over"
([wire.rs:73-145](../../../cli/src/tombstone/wire.rs#L73),
[judged.rs:45-58](../../../cli/src/corelink/judged.rs#L45)). The core registers the family as the
eleventh ([Protocol.hs:120](../../../core/app/CE/Protocol.hs#L120)) and answers it through
the knobbed-table cascade `trend/2` minted, by way of the budgeted shell it shares with
`cancel/1`: rows and knob rows count against one cap together, the first malformed row in
request order is the offence, else the first malformed knob
([Wire.hs:195-220](../../../core/app/CE/Wire.hs#L195),
[Budget.hs:63-72](../../../core/app/CE/Wire/Budget.hs#L63),
[Tombstone.hs:42-57](../../../core/app/CE/Tombstone.hs#L42)). The judgment is these lines
([Cost.hs:64-91](../../../core/app/CE/Tombstone/Cost.hs#L64),
[Budget.hs:57-61](../../../core/app/CE/Wire/Budget.hs#L57),
[Tombstone.hs:77-83](../../../core/app/CE/Tombstone.hs#L77)):

    site(kind, marks, names)  ⇔  names ≥ minName  ∧  (kind ≠ kindProse  ∨  marks ≥ minMarks)
    erased(row)    ⇔  source ∧ 3 ≠ 0  ∧  site(kind, marks, names)
    instructed(row) ⇔  source ∧ 12 ≠ 0  ∧  names ≥ minName  ∧  (kind ≠ kindProse  ∨  marks ≥ minMarks  ∨  negs ≥ minNegs)
    label = |{sites : kind ≠ kindProse}|          prose = |{sites : kind = kindProse}|
    over  ⇔  budget knob sent  ∧  |erased sites| > budget      (strict; no knob, no condition)

A three-wide row is judged by `site` alone. A five-wide row is a site when it is `erased` or
`instructed`; the sites only an instruction made come back as `instructed` (an ascending
subsequence of `sites`) with their own `overInstructed`, and they never count toward `over`; a
prose row binding an avoided name that is neither is counted as `avoidBare`, never judged.
The constants are `minName` = 1, `minMarks` = 1, `minNegs` = 1, `kindProse` = 2 and
`tombstoneRowCap` = 65536 — far above any honest changeset; over the cap the core answers a
complete degraded reply with an empty site table, the condition unevaluated and the reason
`tombstone_too_large`: a changeset the core refused to judge is neither convicted nor cleared
([Cost.hs:28-55](../../../core/app/CE/Tombstone/Cost.hs#L28),
[Tombstone.hs:97-113](../../../core/app/CE/Tombstone.hs#L97)). The reply carries the site
indices in request order, the `rows` / `label` / `prose` counts, `over`, the effective knob
table echoed (empty only for a request that sent no budget, which no leg does) and `degraded`.
Loosening either floor re-opens the replay rounds that measured the conjunction's precision
(§9): the floors are the contract, not tuning
([Cost.hs:39-45](../../../core/app/CE/Tombstone/Cost.hs#L39)).

### 7. Three legs, one tier, one feed

The class speaks at its OWN tier, `[tombstone] tier`: `[guard] mode` does not reach it — a
class with a key of its own decides at that key, the graded zone's precedent. Undeclared, the
tier and the budget are the core's factory row — `deny` and 0 since plan v2.36 step 7, the
promotion the FPR ledger argued (§9), §4.2's route discipline — read off the definition
package, never a second copy on the measuring side; the same table caps a site only an
instruction made at `warn`, whatever the tier, because that row's record holds no event
([Factory.hs:31-58](../../../core/app/CE/Cancel/Factory.hs#L31),
[config/tombstone.rs:51-60](../../../cli/src/config/tombstone.rs#L51)). The one-line way back is
`tier = "observe"`: measured and recorded, silent. A declared tier with no budget judges with
the factory 0, so the first site speaks. A tier outside the four is refused by name at load;
every key of the table is a knob of the canonical form, so spelled at its effective default it
is silence and spelled elsewhere it moves `knobs_digest` — which is why a project that had
spelled `tier = "observe"` or `"deny"`, or `budget = 0`, under the old defaults reads
`FAIL (failed: knobs_digest)` on its first `ce check` after the upgrade, its spelling no
longer the default; `CE_ACCEPT_FENCE=1 ce baseline .` re-pins it
([config/tombstone.rs:1-33](../../../cli/src/config/tombstone.rs#L1),
[config/tombstone.rs:67-77](../../../cli/src/config/tombstone.rs#L67)).

- **PreToolUse** measures the pair against R ∪ the session union: the keys every earlier
  `tombstone` line of the same session recorded, folded in feed order — a line's erased keys
  join, the keys its after side declared again (`revived_hashes`) leave, and a line whose
  write never reached the tree does neither, because that erasure never happened — the hook
  denied it (`applied` false), or left it to the person (`applied` null) and no `settled` line
  followed.
  The observe feed IS the accumulator, as it is for the warn suppression, so an X deleted
  three edits ago still binds the heading written now, and an X written back two edits ago
  does not. A `tombstone` line lands only when there is something to record (this edit erased
  a name, a surface bound a name the session erased, or the edit revived one), and it waits
  for the hook's decision to carry `applied` (`null` under `ask`: the person decides, and the
  PostToolUse leg records what — `ce settle --hook` appends a `settled` line under the same
  `tool_use_id` once the tool has run, plan v2.30 step 5b); the judgment travels over the
  daemon's core link as rows and budget only;
  the hook speaks only when its tier is not `observe` (the budget always rides), the core said
  `over` and the measurement was whole — no pair with a bounded diff; when only
  `overInstructed` holds, it lets the write through with the instructed sentence at the
  factory cap, `warn`
  ([guard/tombstone.rs:1-25](../../../cli/src/guard/tombstone.rs#L1),
  [guard/tombstone.rs:82-118](../../../cli/src/guard/tombstone.rs#L82),
  [guard/tombstone/session.rs:11-59](../../../cli/src/guard/tombstone/session.rs#L11),
  [feed.rs:38-54](../../../cli/src/hookio/feed.rs#L38),
  [proto.rs:85-95](../../../cli/src/daemon/proto.rs#L85),
  [Text/Guard.hs:23](../../../core/app/CE/Text/Guard.hs#L23)).
- **Stop / precommit / commitmsg** measure the whole changeset with an empty erasure session
  (the Stop sees the session's diff at once; it binds the session's live instructions, and
  `ce commitmsg` its own subject), judge over the audit's own core link, and block only
  when three things agree — the tier is `deny`, the core said `over`, and the measurement was
  whole: a pair the batch could not read or whose diff was bounded is counted in the feed
  (`unread_pairs`, `degraded_pairs`) and said in the terminal line, never enforced on; no core
  is a degraded object, never a block and never a silent pass. The reason names who judged
  what, the count, the budget it passed, the first sites, and what to do instead — drop the
  label, or say what replaced it; the git-hook faces print one line for the person: the sites
  when there are any, the degradation when there is no verdict, nothing when the changeset is
  clean. Since plan v2.36 step 7 the Stop also speaks without blocking: at `warn` or `ask` past
  the budget, and for sites only an instruction made, its sentence goes into the one line the
  Stop hook prints as `systemMessage` — shown to the person, not handed to the model — beside
  the session's summary; when the Stop blocks, the same lines ride the block reason. Since
  v2.32 step 5 those sentences and the block bit are the core's `audit` family, asked over the
  audit's own link with the paths as references
  ([audit/tombstone.rs:69-76](../../../cli/src/audit/tombstone.rs#L69),
  [Audit/Document.hs:104-109](../../../core/app/CE/Audit/Document.hs#L104),
  [Audit/Document.hs:149-163](../../../core/app/CE/Audit/Document.hs#L149),
  [Audit/Document.hs:173-214](../../../core/app/CE/Audit/Document.hs#L173),
  [stop.rs:1-34](../../../cli/src/audit/stop.rs#L1),
  [precommit.rs:21-44](../../../cli/src/audit/precommit.rs#L21)). `ce commitmsg` exits 2
  when it cannot read the file it was handed — a gate that cannot see its input must say so —
  1 on a block, 0 otherwise ([commitmsg.rs:16-35](../../../cli/src/audit/commitmsg.rs#L16)).

Every producer writes ONE feed shape, the `tombstone` object (its shape since `ce.observe/0.9.0`): `rev`
(the vocabulary revision — a reader of the ledger must know which tables produced a row),
`erased`, `rows`, every exemption with its witness (`line` for a segment), and `judged` — the
first `SITE_CAP` sites as `file:line kind`, the label / prose split and `over` — or
`judged.degraded` naming why there is none, and `degraded_pairs` when any pair's diff was
bounded. The per-edit leg adds the erased keys, capped at `HASH_CAP`, the session union's
size, `applied`, `tool_use_id` and, when any, `revived_hashes`; the audit lines add `unread_pairs`;
the git-hook faces write theirs with `session_id` null; the PostToolUse leg's `settled` line
carries `file` and `tool_use_id` alone (0.11.0). Since 0.15.0 the per-edit line adds the
erased names that are one wide run as `[key, chars]` (`erased_wide`) and, while instructions
are live, how many the measurement bound (`instructed_live`), and `judged` adds the counts
`instructed` and `avoid_bare` — each only when above zero.
No name text is ever written ([feed.rs:1-4](../../../cli/src/tombstone/feed.rs#L1),
[feed.rs:9-93](../../../cli/src/tombstone/feed.rs#L9),
[guard/tombstone.rs:91-93](../../../cli/src/guard/tombstone.rs#L91),
[schema.rs:96-115](../../../cli/src/hookio/schema.rs#L96),
[schema.rs:145](../../../cli/src/hookio/schema.rs#L145)). The feed is the FPR ledger's raw material
and the evaluation set's; its shape is pinned by the observe golden (§9).

### 8. Residual risks, stated

- **Single-word names count.** `legacy`, `truncate`, `nul`, `mentioned` are all above the
  three-character floor and in no table; four of the six true positives the replay found bound
  a single word. The 2026-09-04 ruling keeps them and keeps the floor — a false site on a
  common word is a `[tombstone] terms` entry away, by the repository's own word
  ([FPR-TOMBSTONE.md:128-134](../../FPR-TOMBSTONE.md#L128)).
- **CJK is measured at word boundaries only.** A Chinese phrase is one token of the word cut —
  the segmentation limit the spec states rather than solves — so a wide name is spelled only
  where a run is a heading, a list lead or an identifier by itself, survives only as a whole
  word, and is bound in prose by substring; a Chinese frame is read inside one run or before
  an ASCII name ([frames.rs:10-13](../../../cli/src/tombstone/frames.rs#L10),
  [names.rs:38-40](../../../cli/src/tombstone/names.rs#L38),
  [DEVELOPMENT_PLAN.md:125](../../DEVELOPMENT_PLAN.md#L125)).
- **The session union forgets what the tree shows restored.** A name written back by a
  later Write/Edit leaves it (`revived_hashes`), a denied write's erasure never enters it,
  and since plan v2.30 step 5b a key the erasing file declares again on disk — put back by a
  `git checkout` or another tool, outside the hook path — leaves it at the next PreToolUse
  (`restored_on_disk`: one bounded read of each erasing file; a file that cannot be read
  restores nothing), so a still-later `(no X)` binds no name the tree carries; the Stop leg,
  which reads the whole session's diff at once with an empty union, sees the same survival
  ([guard/tombstone/session.rs:11-112](../../../cli/src/guard/tombstone/session.rs#L11),
  [audit/tombstone.rs:211-224](../../../cli/src/audit/tombstone.rs#L211)).
- **A `///` doc comment is one paragraph to docdup since `DOCDUP_REV` 5.** Its tree-sitter
  node ends at column 0 of the next row, and until the v2.28 amendment (2026-09-04) the merge
  rule read that end row, so consecutive `///` lines never merged the way `//` runs do and a
  mark on one line with the name on the next was two sentences about two things; the rule now
  reads the node's last content row, so a Rust doc sentence broken across lines is one sentence
  here as it is to docdup (the merge rule is docdup's, not this class's)
  ([segments.rs:207-234](../../../cli/src/docdup/segments.rs#L207)).
- **Only judged languages are measured.** A pair whose after path is not a judged language is
  dropped before any text is read, and the prose surface is whatever docdup extracts segments
  for; a scan-only file can hold a tombstone this class never sees
  ([texts.rs:58-66](../../../cli/src/tombstone/texts.rs#L58),
  [guard/envelope.rs:57-62](../../../cli/src/guard/envelope.rs#L57)).
- **Bounded reads under-count, never over-count — and stand a leg down.** Pairs past
  `PAIR_CAP`, and pairs with a side the batch or the bounded read refused, are counted back as
  unread and not measured, so a name erased there cannot bind; a pair whose line diff was
  bounded is measured and counted as degraded; on either count the legs record and never
  enforce ([texts.rs:15-24](../../../cli/src/tombstone/texts.rs#L15),
  [surfaces.rs:55-64](../../../cli/src/tombstone/surfaces.rs#L55)).
- **An instruction is read by its words, never by the scope it left unsaid.** "Remove X" often
  means X in one place, and X written elsewhere later is usually fine; no deterministic reading
  recovers that scope, so the instruction source is narrowed by its limits instead (§2) and a
  site it alone made is said at warn at most. Its record is empty: 16,356 judgeable edits of
  the local session records and 1,252 commit subjects bound no instructed site, so no reading
  argues a higher tier ([FPR-RESIDUE.md:18](../../FPR-RESIDUE.md#L18)).
- **Intent is not read.** A frame is a frame: `no_std` is an absence word whole and spells
  nothing, but a genuinely new `(no cache)` heading written in the same change that removed a
  `cache` module is a site by construction, and the way out is the reason's — say what
  replaced it. `ce:allow(tombstone)` is deliberately unwired: a residue class that a pragma in
  the residue itself could wave through would measure nothing
  ([tombstone_guard.rs:209-221](../../../cli/tests/it/tombstone_guard.rs#L209)).
- **The message is Markdown by fiat**, and its comment prefix is the repository's
  `core.commentChar` / `core.commentString` — matched by their exact names, taken byte for
  byte, the last one set winning ([commitmsg.rs:35-64](../../../cli/src/audit/commitmsg.rs#L35)). The
  deprecated `auto` (gone with git 3.0) is read back from what git wrote, since git records its
  pick nowhere: the scissors line, else the status block — the trailing run of two or more lines
  opening with one of `#;@!$%^&|:`, git's own order — names the character; a file with neither
  had no editor run, and git's cleanup then strips nothing, so every line is measured, `#`-led
  ones included ([commitmsg.rs:66-105](../../../cli/src/audit/commitmsg.rs#L66)).

### 9. Acceptance

**The FPR replay is the class's admission ticket** ([FPR-TOMBSTONE.md](../../FPR-TOMBSTONE.md)).
`tombstone_replay` walks a git first-parent history as an edit stream — every commit one
changeset, parent blob before and child blob after, the same `measure` the hooks run, the same
`tombstone/2` judgment over one core link — and prints every seated site with the name it bound
and an excerpt, for arbitration
([tombstone_replay.rs:1-12](../../../cli/tests/it/tombstone_replay.rs#L1)). Two corpora: the
last 400 commits of `requests` and this repository's whole history. Eleven rounds, each fixing
one class of DEFINITION defect and re-running in full — never a threshold: the prose surface
read only added lines (round 1: 123 → 68 hit commits on self), the framed window admitted on
neither side (round 2, which also emptied requests: 1 → 0 hit commits), inline code spans
keeping alive but declaring nothing (round 3: 64), the conjunction per sentence (round 4: 11),
literals declaring nothing (round 5: 7), arbitration (round 6: 7 commits / 9 sites = 6 true
positives, 3 in-between sites all on the plan book's version banner, 0 false), the segment
witness (round 7: 4 / 6), the codex review's definition fixes re-run as round 8 —
sentences cut in the whole segment, quoted rows out of a body, exactly three-part versions,
compound terms whole, distinct names, the message a surface only: 4 / 6 on 536 events, the
same six true positives — and the `///` merge (`DOCDUP_REV` 5, v2.28) re-run as round 9: 6 / 9
on 537 events, the six true positives plus two more in the codex batch's own prose (a doc
comment and this booklet narrating what the erased `added_lines` helper did; both reworded
in the next commit) and the ledger's first surviving false positive — a `///` sentence that
now spans lines, `used to` on one and the common noun `docs` on the next, bound to a local
variable `docs` that commit erased (the single-word-name cost the ruling accepted) — and the
keyword table and strict ledger versions (`TOMBSTONE_REV` 2, v2.35) re-run as round 10 on a
history grown to 852 events: 10 / 13: round 9's nine sites unchanged (eight true positives and
one false positive), plus one true positive and three false positives in the newer history, each a common noun (`subject`,
and two Chinese ones) that happened to spell an identifier the commit erased; and the comment
leaders taken out of the sentence (`TOMBSTONE_REV` 3) re-run as round 11: 11 / 15, round 10's
thirteen sites unchanged plus two true positives in one commit, doc comments whose name and
`used to` the `//!` leader's `!` had cut into two sentences. The gate
is ≤ 1 % of events: requests 0 / 400 from round 3 on; self 3 / 530 = 0.57 % at round 6 under
the ruling's reading (provenance narrative counts as residue, the in-between sites are
counted as false), 7 / 530 = 1.32 % if the true positives are counted against it too — stated
in the ledger as such; rounds 7 and 8: 0 strict, 4 / 531 and 4 / 536 = 0.75 % conservative;
round 9: 1 / 537 = 0.19 % strict, 6 / 537 = 1.12 % conservative — the conservative reading
is over the line by one commit, and the ledger says so rather than moving the line; round 10:
4 / 852 = 0.47 % strict, 10 / 852 = 1.17 % conservative, over the line again and stated so;
round 11: the same 4 / 852 strict, 11 / 852 = 1.29 % conservative. The
ledger carries the exact 95 % Clopper–Pearson interval of every row (0 / 400 → 0–0.918 %,
1 / 537 → 0.005–1.033 %, 6 / 537 → 0.411–2.416 %) and calls itself what it is: calibration
evidence on two corpora, not a bound on the field ([FPR-TOMBSTONE.md:24-34](../../FPR-TOMBSTONE.md#L24),
[FPR-TOMBSTONE.md:49-59](../../FPR-TOMBSTONE.md#L49),
[FPR-TOMBSTONE.md:106-116](../../FPR-TOMBSTONE.md#L106)). The K = 3 derivation is the ledger's
own table (§5). The replay stays a standing `#[ignore]` leg under the EVAL-SET retirement
rule; its command line is the ledger's last section.

**The write-time reading and the promotion.** The rounds above judge one changeset per commit,
the Stop's unit. Plan v2.36 step 4 replayed the PreToolUse leg itself — every edit of the
local session records, with the session union, judged at budget 0: 16,356 judgeable edits, 43
sites, arbitrated as 6 true residue, 22 ledger-like in-between sites and 15 false — 0.09 %
wide, 37 / 16,356 = 0.23 % strict, exact 95 % upper bound 0.312 % (the ledger's write-time
section). On round 11's strict 4 / 852 and requests' 0 / 400, with that write-time reading
beside them, plan v2.36 step 7 shipped the class at `deny` with budget 0 under the owner's
ruling of 2026-12-06; the gate `it/residue_factory_gate.rs` in the tests submodule recomputes
the tombstone row of the core's factory table from the ledger's latest round and its requests
row, so a ledger that stopped arguing for `deny` turns it red
([FPR-TOMBSTONE.md:154-169](../../FPR-TOMBSTONE.md#L154),
[Factory.hs:31-35](../../../core/app/CE/Cancel/Factory.hs#L31)).

**The core's contract** is six probes: the conjunction's truth table; a mixed request naming
its sites, splitting them and judging the budget; no budget, no condition; the budget boundary
strict; every refusal naming its offender (`row 0: kind outside 0..2`, `knob 0: unknown knob
code`, …); an over-cap request degrading to an empty table with the condition unevaluated
([TombstoneProps.hs:34-39](../../../core/test/TombstoneProps.hs#L34)).

**The measurement's contract** is pinned per module in the tests submodule: the vocabulary
(every table lower-cased, unique, disjoint from the reserved words, the floors nesting —
[unit/tombstone/vocab.rs](../../../cli/tests/unit/tombstone/vocab.rs)), the word cut and the
frames ([unit/tombstone/frames.rs](../../../cli/tests/unit/tombstone/frames.rs)), the name
floor and survival — a move is not an erasure, a name that recurs only inside a frame is, a
framed window is no name on either side, a wide name survives only as a whole word
([unit/tombstone/names.rs](../../../cli/tests/unit/tombstone/names.rs)) — the surfaces
([unit/tombstone/surfaces.rs](../../../cli/tests/unit/tombstone/surfaces.rs)), the four
witnesses ([unit/tombstone/role.rs](../../../cli/tests/unit/tombstone/role.rs)), the text
loader ([unit/tombstone/texts.rs](../../../cli/tests/unit/tombstone/texts.rs)), the wire rows
and every named non-judgment ([unit/tombstone/wire.rs](../../../cli/tests/unit/tombstone/wire.rs)),
the hub's rows, exemptions and feed object
([unit/tombstone.rs](../../../cli/tests/unit/tombstone.rs)), and the candidate rows — a
compound term whole, a message a surface and not a side, a name written twice one name
([unit/tombstone/candidates.rs](../../../cli/tests/unit/tombstone/candidates.rs)). End to end,
each leg has its own battery — the PreToolUse leg seating a bracketed, a bare and a prose
site, nothing erased meaning no line at all
([tombstone_guard.rs](../../../cli/tests/it/tombstone_guard.rs)), a name erased edits ago
still binding, a name written back leaving the union, the declared tier and budget deciding
with `applied` recorded while `observe` stays silent
([tombstone_guard_session.rs](../../../cli/tests/it/tombstone_guard_session.rs)); the Stop and
precommit legs judging one site across two files, exempting and counting a changelog, a ledger
segment and a declared ledger, measuring an excluded path by nobody, keeping a moved name
alive, blocking at `deny` over budget and saying `over` in the feed, and erasing nothing on an
unborn HEAD ([tombstone_audit.rs](../../../cli/tests/it/tombstone_audit.rs)); the commit-msg
face measuring the message and not its comment lines, refusing at `deny` with the message's
line named, reading the repository's own comment keys exactly, seating the subject as a label,
and exiting 2 on an unreadable file
([tombstone_commitmsg.rs](../../../cli/tests/it/tombstone_commitmsg.rs)). The feed shape is
the observe golden's, `tombstone`, `precommit` and `commitmsg` entries included
([feed.golden.json](../../../contracts/fixtures/observe-feed/feed.golden.json)); the Stop audit
and the git-hook faces are one row of the three-face parity table
([face_parity.rs](../../../cli/tests/it/face_parity.rs)).
