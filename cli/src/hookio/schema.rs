//! The observe feed's schema id and its history (split from hookio.rs
//! at the 300-line line, plan v2.36 step 5): every version's change
//! beside the one constant that names the current one.

/// Observe-feed line schema id, stamped on every entry; bump on any
/// shape change (plan §7.1 discipline — the feed is the M4
/// evaluation-set raw material, so its shape is a contract, pinned
/// by contracts/fixtures/observe-feed/feed.golden.json).
///
/// 0.16.0 (plan v2.36 steps 5 and 6) adds the `cancel` event, the
/// cancel class's PreToolUse line — `rows`, `judged` (`sites` as
/// `file:line kind`, the counts `commented`, `switched`, `overridden`,
/// `inverse`, `shell`, `over`) or `judged.degraded`, `degraded_pairs` /
/// `unparsed` / `flow_unread` when any, `mode`, `file`, `applied` —
/// and the audit lines' `cancel` object of the same shape (plus
/// `unread_pairs`). Step 7 (additive, the version unreleased): each kind
/// judges at its own tier, the factory value unless declared, so the
/// lines land wherever a kind is on — `judged` adds `overWarn` and
/// `overDeny` (the core's tier-group conditions), the line and the
/// object add `tiers` (each kind that is on, by name), and `mode` is the
/// strongest of them; with every kind off (`[cancel] tier = "off"`) a
/// repository writes the lines it wrote at 0.15.0.
/// Step 7 also (additive, same version): an audit line with
/// `dup_blocks > 0` adds `novel_blocks` — how many of them the change
/// brought (audit/novel.rs) — or `novel_unread` naming why that could
/// not be counted; a line with no duplicate block is unchanged.
///
/// 0.15.0 (plan v2.36 step 2) adds the `instruct` event, the
/// UserPromptSubmit leg (guard/prompt.rs): integers only — `names`
/// `[[key,kind,shapes]]`, `wide` `[[key,chars,kind,shapes]]`, `revoked`
/// keys, the counters and `index`; `clipped` only when true. v2.36 step 3
/// (additive): a prompt while a key is live ticks (empty tables, zero
/// counters); `tombstone` lines and objects add `instructed_live`, `erased_wide`
/// `[[key,chars]]`, `judged.instructed` and `avoid_bare` when non-empty.
///
/// 0.14.0 (v2.35 guard lane): the PreToolUse classes judge what a
/// write ADDS. A `budget` line (written for every write past the
/// line) carries `before_lines` and exactly one of `kind` (`crossing`
/// | `growth`, a refused write), `carried: true` (a write that keeps or
/// shrinks a file already past the line: recorded, not refused) or
/// `before_unread` (the size before could not be read: refused as
/// before, with a top-level `degraded` string); a `zone` line carries
/// `before_lines` and `carried: true` on a write that does not grow
/// the file (its tier then does not fire, `zone_tier` reads
/// `observe`); a `probe` line whose Edit the hook could not apply
/// carries `unapplied` (`absent` | `unreadable` | `no_match` |
/// `ambiguous`) — and for `unreadable` a nested `apply.degraded`
/// stamp; a `probe` line whose novel matches went to the relocation
/// stage carries `relocated` (how many the core judged relocations —
/// all of them, and the class did not refuse) or `relocation` (why the
/// stage could not credit: no git, a cap, an unread blob, the core);
/// the PostToolUse leg re-measures the file that landed in the shared
/// index (GD7) and, when that fails, writes a `settled` line carrying
/// `reindex.degraded` (a settled line without an ask behind it is that
/// record alone). An envelope the hook cannot read leaves the same
/// `degraded` / `reason` line the inert hook writes, in the feed of the
/// project the hook runs in: over the cap, not JSON, a cwd that is not
/// a native path, or no cwd at all. The `fourclass` object on a
/// `stop_audit` line may carry `unread_pairs`: the changed pairs the
/// daemon's loader could not read (a side missing, binary or past the
/// read cap, a pair past the pair cap), never read as clean. Every
/// prior key keeps its shape.
///
/// 0.13.0 (plan v2.32 step 2 follow-up): a hook left inert by an
/// unreadable definition package writes one line — `probe` /
/// `settle` / `stop_audit` / `health` with `degraded` true and
/// `reason` (hookio/inert.rs); since 1.9.2 the git-hook faces too
/// (`precommit` / `commitmsg`, which then skip with exit 0). Every
/// prior key keeps its shape.
///
/// 0.12.0 (plan v2.31 step 5): the `flow` event (`mode` = `[flow]
/// tier`; a `flow` object: `units`, `before` / `after` finding counts,
/// `novel`, `kinds` by name, `judged`, or `degraded`) and the OPTIONAL
/// `flow` object on audit lines (`files`, `units`, `findings`, `kinds`,
/// `judged`, or `degraded`). Every prior key keeps its shape.
///
/// 0.11.0 (plan v2.30 step 5b): every line the PreToolUse hook writes
/// carries `tool_use_id` (Claude Code's identity for the tool call, when
/// the envelope has one); the `probe` line carries `decision`, the tier
/// the hook decided the event at (`observe` when nothing was emitted,
/// else `warn` / `ask` / `deny`); the `settled` event (`file`,
/// `tool_use_id`) is the PostToolUse leg's record that the tool ran after
/// an `ask` — the person let the write through — and a `tombstone` line's
/// `applied` null is read through it. Every prior key keeps its shape.
///
/// 0.10.0 (plan v2.29 step 6): the OPTIONAL `similar` object on
/// `stop_audit` lines — the same-role advisor asked about every unit
/// the session added (`new_units`, `queried`), `rows` of `{unit, twin,
/// score}` for those whose top-1 the core judged same-role over
/// similar/1, `degraded` naming why the core did not judge; absent
/// when there is nothing to say. The `fourclass` object may carry
/// `recovered: <n>` on the first report after the daemon's core link
/// came back from n failed spawn attempts (7.0.0, O63 — the retry
/// budget backs off and never closes). Every prior key keeps its shape.
///
/// 0.9.0 (plan v2.27): the `tombstone` object is judged over the wire
/// (tombstone/1) — its counts and sites live under `judged` (`sites` as
/// `file:line kind`, `label`, `prose`, `over`), or `judged.degraded`
/// names why there is none; `rows` counts the candidate surfaces sent;
/// an `exempt` entry may carry `line` (a segment) and `why: declared`
/// (a file `[tombstone] ledger` names); a `tombstone` event's `mode`
/// is the class's own `[tombstone] tier`; the `commitmsg` event (plan
/// v2.27 step 5) is `precommit`'s line written by `ce commitmsg` over
/// the staged set plus the message, session null like precommit's. A
/// `tombstone` event carries `applied` — true when the hook let the
/// write through, false when it denied it (that erasure never
/// happened, and the session union skips the line), null under `ask`
/// (the person decided, the hook cannot see what) — and, when any,
/// `revived_hashes`: session keys its after side declares again, which
/// leave the union. `degraded_pairs` (any producer) counts pairs whose
/// line diff was bounded and `unread_pairs` (audit lines) the pairs the
/// batch could not read: an incomplete measurement is recorded, never
/// enforced (codex review 2026-09-04).
/// Replaces 0.8.0's Rust-judged `label` / `prose` / `sites` — a named
/// break of a shape no release carried.
///
/// 0.8.0 adds the `tombstone` event (the per-edit leg of plan v2.26's
/// residue measurement, feed-only in every tier) and the OPTIONAL
/// `tombstone` object on `stop_audit` / `precommit` lines; every
/// prior key keeps its shape.
///
/// 0.7.0 re-defines `matches` on `probe` events (K step 11 novel-
/// duplication semantics): the count of matches the REPLACED content
/// did not already carry (guard::novel_matches), where it was the
/// raw probe-match count before. No key changes shape; the bump
/// marks the semantic break, because pre/post counts are not
/// comparable as FPR raw material — and that material is this
/// feed's whole job.
///
/// 0.6.0 adds the OPTIONAL `zone_tier` key on `zone` events (plan
/// v2.7 ①): present exactly when ce.toml arms the zone→tier map —
/// the tier the mapped position resolved to, so the feed records
/// what the armed rule DID, not only where the write landed.
///
/// 0.5.0 adds the `zone` event (plan v2.6 §A observe leg): a write
/// landing inside the graded size zone (S, H] — soft/hard/position
/// per line, the per-rule record any future zone→tier promotion
/// must argue its FPR case from.
///
/// 0.4.0 adds the `budget` event (§4.2 step-2 per-rule firing records).
///
/// 0.2.0 adds `session_id`: without it the D2-2 session count and
/// the D2-1 sample purity could not be measured (49 entries, one hour,
/// no way to tell one session from ten).
pub const OBSERVE_SCHEMA: &str = "ce.observe/0.16.0";
