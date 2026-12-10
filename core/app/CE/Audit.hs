-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | audit.request handler (M9 batch 7 slice 7): the tenth judgment
-- family — the session/commit duplication VERDICT behind the Stop
-- audit and `ce precommit`. Rust measures set membership (is each
-- side of each clone block among the session's changed files) and
-- sends one [aTouched, bTouched] bit row per block; this family
-- answers which rows convict and whether the session may end. Paths
-- never cross the wire (§5.9.2) — row index is identity and Rust
-- re-labels on return. Knobless like erase/1: zero tolerance is not
-- tunable — a knob that tolerated one touched duplicate would be a
-- licence to stack.
--
-- The optional `counts` table (10.2.0, plan v2.36 step 7): one
-- [head, now] row per audit row — the occurrences of the block's token
-- run in the changed part of the tree at HEAD and now. With it the
-- reply also names the NOVEL rows (CE.Audit.Cost.novelRow) in `novel`
-- and counts them; a request without it is answered as before, byte
-- for byte. Rust sends it in a second request over the rows the first
-- one convicted, so the extra reads happen only when something did.
module CE.Audit (respond) where

import CE.Audit.Cost (auditBlockCap, dupTolerance, judgeRow, novelRow)
import CE.Wire (Respond, RowsReq (..), knoblessRows, resultLine, rowCheck, tooLarge)
import qualified CE.Wire.Families as F
import Data.Aeson (Value (Object), eitherDecodeStrict, parseJSON, (.=))
import qualified Data.Aeson.KeyMap as KM
import Data.Aeson.Types (Pair, parseEither)
import qualified Data.ByteString.Char8 as B8
import Data.Foldable (asum)

-- | The `counts` key as it rode: Nothing = absent, Left = present but
-- not a table of integer rows, Right = the table.
type Counts = Maybe (Either String [[Integer]])

-- | The shared knobless cascade with this family's bindings
-- (CE.Wire.knoblessRows): every row [aTouched, bTouched], both
-- strict booleans — a count smuggled in as a bit would judge
-- as touched and must refuse by name instead — and, when it rode,
-- the counts table's own contract.
respond :: Respond
respond proto line =
  knoblessRows F.audit auditBlockCap rowShape (countsOffence counts) (degraded proto counts) (judged proto counts) line
 where
  counts = countsOf line

-- | The `counts` key read off the same request line (the shared
-- request record carries no audit-only key; a line that does not
-- decode is the cascade's bad_request, never this reader's).
countsOf :: B8.ByteString -> Counts
countsOf line = case eitherDecodeStrict line of
  Right (Object o) -> parseEither parseJSON <$> KM.lookup "counts" o
  _ -> Nothing

rowShape :: Int -> [Integer] -> Maybe String
rowShape = rowCheck "row" "malformed row (need [aTouched,bTouched])" 2 checks
 where
  checks bits
    | any (`notElem` [0, 1]) bits = Just "touched bit not a boolean"
    | otherwise = Nothing

-- | The counts table's contract, past the rows': a table, one row per
-- audit row, each [head, now] with no negative count.
countsOffence :: Counts -> RowsReq -> Maybe String
countsOffence counts req = case counts of
  Nothing -> Nothing
  Just (Left _) -> Just "counts: not a table of [head,now] rows"
  Just (Right table)
    | length table /= length (rowsOf req) ->
        Just ("counts: " <> show (length table) <> " rows for " <> show (length (rowsOf req)) <> " audit rows")
    | otherwise -> asum (zipWith countShape [0 :: Int ..] table)
 where
  countShape = rowCheck "count" "malformed count (need [head,now])" 2 negative
  negative row
    | any (< 0) row = Just "negative count"
    | otherwise = Nothing

judged :: String -> Counts -> RowsReq -> B8.ByteString
judged proto counts req = reply proto counts req dups novel False
 where
  indexed = zip [0 :: Integer ..] (rowsOf req)
  dups = [i | (i, row) <- indexed, judgeRow row]
  novel = case counts of
    Just (Right table) -> [i | ((i, row), c) <- zip indexed table, novelRow row c]
    _ -> []

-- | Over-cap: a complete degraded reply that FAILS with an empty
-- conviction table — an index the core refused to judge licenses
-- nothing, and the CLI's fail-open discipline turns this into a
-- VISIBLE degraded skip, never a silent pass. Nothing is novel.
degraded :: String -> Counts -> RowsReq -> B8.ByteString
degraded proto counts req = reply proto counts req [] [] True

-- | The audit.result object: the convicted row indices in request
-- order, and fail = the zero-tolerance verdict itself (more
-- convictions than dupTolerance, or a degraded reply); with a counts
-- table, the novel row indices and their count beside them.
reply :: String -> Counts -> RowsReq -> [Integer] -> [Integer] -> Bool -> B8.ByteString
reply proto counts req dups novel isDegraded =
  resultLine
    proto
    F.audit
    (rowsId req)
    (["dups" .= dups, "fail" .= (isDegraded || toInteger (length dups) > dupTolerance)] <> withCounts ["novel" .= novel])
    (["rows" .= length (rowsOf req), "dups" .= length dups] <> withCounts ["novel" .= length novel])
    (tooLarge F.audit isDegraded)
 where
  withCounts :: [Pair] -> [Pair]
  withCounts pairs = maybe [] (const pairs) counts
