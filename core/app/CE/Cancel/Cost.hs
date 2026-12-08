-- | The cancel family's constants (plan v2.36 step 5; design booklet
-- docs/reference/residue-track.md §5): the floors that decide which
-- measured candidates are sites. Rust measures five integers per
-- candidate — its kind, the tokens it disabled, the lines or statements
-- before and after, and one extra integer whose meaning the kind fixes;
-- which rows are sites and whether a changeset is over its budget is
-- judgment and lives here. Every rule below is a consequence of these
-- numbers.
module CE.Cancel.Cost (
  cancelRowCap,
  kindCommented,
  kindShell,
  acceptedKinds,
  commentedMinTokens,
  commentedMinLine,
  shellMinTokens,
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

-- | Kind 4, `shell`: a unit kept its signature and lost what it did.
-- Row `[4, tokens, old, new, extra]`: a hollowed body (extra bit 1
-- clear) carries the before body's tokens and both statement counts; a
-- parameter renamed to `_` + its old name (bit 1 set) carries the
-- before body's reads of it, old = new = 1.
kindShell :: Integer
kindShell = 4

-- | The kinds this version judges; kinds 1, 2 and 3 are refused by
-- name until their definitions land.
acceptedKinds :: [Integer]
acceptedKinds = [kindCommented, kindShell]

-- The three floors below rest on the synthetic cases alone
-- (contracts/eval/residue-cases-v1.json): the step-5 replay records
-- held no kind-0 candidate and no true kind-4 case, so no record
-- calibrates them; they keep their start values, which the synthetic
-- cases' expected verdicts hold.

-- | A commented run disables at least this many code tokens in all…
commentedMinTokens :: Integer
commentedMinTokens = 4

-- | …and at least one of its lines carries this many: a single short
-- line (`# x = 1`) is a note more often than a disabled statement.
commentedMinLine :: Integer
commentedMinLine = 3

-- | A hollowed body had at least this many tokens: a small body turned
-- into `pass` lost little that a reader would miss.
shellMinTokens :: Integer
shellMinTokens = 8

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
isSite [kind, tokens, _, _, extra]
  | kind == kindCommented = tokens >= commentedMinTokens && extra >= commentedMinLine
  | kind == kindShell && testBit extra bitParam = not (testBit extra bitFixed) && tokens >= 1
  | kind == kindShell = tokens >= shellMinTokens
isSite _ = False -- unreachable behind the row contract; refuse, never convict
