-- | The cancel family's constants (plan v2.36 steps 5 and 6; design
-- booklet docs/reference/residue-track.md §5): the floors that decide
-- which measured candidates are sites. Rust measures five integers per
-- candidate — its kind, the tokens it disabled, the lines or statements
-- before and after, and one extra integer whose meaning the kind fixes;
-- which rows are sites and whether a changeset is over its budget is
-- judgment and lives here. Every rule below is a consequence of these
-- numbers.
module CE.Cancel.Cost (
  cancelRowCap,
  kindCommented,
  kindSwitched,
  kindOverridden,
  kindInverse,
  kindShell,
  commentedMinTokens,
  commentedMinLine,
  switchedMinTokens,
  shellMinTokens,
  inverseMinTokens,
  bitFixed,
  bitParam,
  bitRaiser,
  extraMax,
  isSite,
) where

import Data.Bits (testBit)

-- | Row ceiling: one row per candidate of one changeset. 65536 is far
-- above any honest changeset; over-cap answers a complete degraded
-- reply.
cancelRowCap :: Integer
cancelRowCap = 65536

-- | Kind 0, `commented`: a run of code lines that became inert lines
-- with the same text. Row `[0, tokens, old, new, extra]`: the code
-- tokens of the before lines, the lines matched unchanged (wrapped in a
-- comment or an inert string), the lines matched behind a comment
-- leader, and the largest single before line's tokens.
kindCommented :: Integer
kindCommented = 0

-- | Kind 1, `switched`: live statements were switched off without
-- being deleted. Row `[1, tokens, old, new, extra]`: the code tokens of
-- the kept lines switched off, how many kept code lines, how many added
-- code lines beside them, and the way — extra 0 a new literally false
-- guard over them, extra 1 a new unreachable run holding them.
kindSwitched :: Integer
kindSwitched = 1

-- | Kind 2, `overridden`: a later write or definition took over an
-- earlier one that stayed. Row `[2, tokens, old, new, extra]`: extra 0
-- a kept statement that became a dead store (its tokens, old = 1, the
-- added later writes of its variable); extra 1 a kept unit a later
-- same-key definition replaces (its body tokens, old = 1, the units
-- added after it).
kindOverridden :: Integer
kindOverridden = 2

-- | Kind 3, `inverse`: something was added and taken back in the same
-- place. Row `[3, tokens, old, new, extra]`: the code tokens of the
-- term (extra 0, a sum adding and subtracting it) or of the first
-- statement (extra 1, a call or an augmented assignment undone by its
-- inverse), and how many of the two halves stand on kept and on added
-- lines.
kindInverse :: Integer
kindInverse = 3

-- | Kind 4, `shell`: a unit kept its signature and lost what it did.
-- Row `[4, tokens, old, new, extra]`: a hollowed body (extra bit 1
-- clear) carries the before body's tokens and both statement counts; a
-- parameter renamed to `_` + its old name (bit 1 set) carries the
-- before body's reads of it, old = new = 1.
kindShell :: Integer
kindShell = 4

-- The floors below rest on the synthetic cases alone
-- (contracts/eval/residue-cases-v1.json): the step-5 replay records
-- held no kind-0 candidate and no true kind-4 case, so no record
-- calibrates them; they keep their start values, which the synthetic
-- cases' expected verdicts hold. Kinds 1-3 start where plan v2.36 step
-- 6 put them, before their own records.

-- | A commented run disables at least this many code tokens in all…
commentedMinTokens :: Integer
commentedMinTokens = 4

-- | …and at least one of its lines carries this many: a single short
-- line (`# x = 1`) is a note more often than a disabled statement.
commentedMinLine :: Integer
commentedMinLine = 3

-- | The kept lines a switch turned off carry at least this many code
-- tokens: one bare token (`pass`, `break`) disabled nothing a reader
-- would miss.
switchedMinTokens :: Integer
switchedMinTokens = 2

-- | A hollowed body had at least this many tokens: a small body turned
-- into `pass` lost little that a reader would miss. A replaced
-- definition (kind 2, extra 1) meets the same floor for the same
-- reason.
shellMinTokens :: Integer
shellMinTokens = 8

-- | An undone term or statement carries at least this many code tokens:
-- any; the pair itself is the evidence.
inverseMinTokens :: Integer
inverseMinTokens = 1

-- | Kind 4's extra bits: 0 = the signature is fixed by a contract the
-- syntax shows (a parameter row), 1 = a parameter row, 2 = the stub is
-- a raiser (a body row). The largest extra a row may carry.
bitFixed, bitParam, bitRaiser :: Int
bitFixed = 0
bitParam = 1
bitRaiser = 2

extraMax :: Integer
extraMax = 7

-- | One row's verdict. A parameter row is a site unless a contract
-- fixes the signature; it always reads the name at least once (the
-- measuring side sends no row otherwise, the floor restates it).
isSite :: [Integer] -> Bool
isSite [kind, tokens, old, new, extra]
  | kind == kindCommented = tokens >= commentedMinTokens && extra >= commentedMinLine
  | kind == kindSwitched = old >= 1 && tokens >= switchedMinTokens
  | kind == kindOverridden = old >= 1 && new >= 1 && (extra == 0 || tokens >= shellMinTokens)
  | kind == kindInverse = new >= 1 && tokens >= inverseMinTokens
  | kind == kindShell && testBit extra bitParam = not (testBit extra bitFixed) && tokens >= 1
  | kind == kindShell = tokens >= shellMinTokens
isSite _ = False -- unreachable behind the row contract; refuse, never convict
