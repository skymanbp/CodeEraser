-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | tombstone.request handler (plan v2.27 step 4; tombstone/2 since
-- plan v2.36 step 3): the eleventh judgment family — the
-- tombstone-residue VERDICT behind the PreToolUse guard, the Stop
-- audit and `ce precommit`. Rust measures every candidate surface a
-- changeset wrote and sends one row per surface (a row with both
-- counts zero is not sent: absence is zero), every row of a request of
-- ONE width: [kind, marks, erasedNames] (width 3, read and answered as
-- tombstone/1 did), or [kind, marks, names, negs, source] (width 5: the
-- names' source mask and the sentence's negations; erased and
-- instructed sites are judged apart, CE.Tombstone.Cost). Names and
-- paths never cross the wire (§5.9.2) — row index is identity and
-- Rust re-labels on return. One knob, code 0 = the budget; absent =
-- feed-only, the condition is never evaluated.
module CE.Tombstone (kindNames, respond) where

import CE.Tombstone.Cost
import CE.Wire (Respond, RowsReq (..), knobTable, knobbedRows, resultLine, rowCheck, tooLarge)
import qualified CE.Wire.Families as F
import Data.Aeson ((.=))
import Data.Aeson.Types (Pair)
import qualified Data.ByteString.Char8 as B8

-- | The row kinds by code, as a site names its kind (`file:line kind`;
-- the measuring side's `Kind::name`, read by the guard and audit
-- sentences, plan v2.32 step 5); the codes are CE.Tombstone.Cost's.
kindNames :: [String]
kindNames = ["bracketed", "bare", "prose"]

-- | The declared budget, if any (later rows win, as applyRows would).
budgetOf :: RowsReq -> Maybe Integer
budgetOf req = case [v | [c, v] <- knobsOf req, c == budgetCode] of
  [] -> Nothing
  vs -> Just (last vs)

-- | A width-5 request: its first row is five wide. An empty table, or
-- a first row of any other width, is read by the width-3 contract, as
-- tombstone/1 read it.
wide :: RowsReq -> Bool
wide req = case rowsOf req of
  (r : _) -> length r == 5
  [] -> False

-- | The shared knobbed-table cascade with this family's bindings
-- (CE.Wire knobbedRows): the rows-and-knobs cap, the row contract of
-- the request's width, the knob contract — one code today — and the
-- two replies.
respond :: Respond
respond = knobbedRows F.tombstone tombstoneRowCap rowShape knobsOffence degraded judged

-- | One row's contract at the request's width. A row of the other
-- width (3 or 5) makes a mixed table, refused by name; any other width
-- is malformed at the request's width.
rowShape :: RowsReq -> Int -> [Integer] -> Maybe String
rowShape req i row
  | length row `elem` [3, 5] && length row /= width = Just ("row " <> show i <> ": mixed row widths (one width per request)")
  | wide req = rowCheck "row" "malformed row (need [kind,marks,names,negs,source])" 5 rowChecks5 i row
  | otherwise = rowCheck "row" "malformed row (need [kind,marks,erasedNames])" 3 rowChecks i row
 where
  width = if wide req then 5 else 3

rowChecks :: [Integer] -> Maybe String
rowChecks row = case row of
  [kind, marks, names]
    | kind < 0 || kind > kindProse -> Just "kind outside 0..2"
    | marks < 0 || names < 0 -> Just "negative count"
  _ -> Nothing

-- | A width-5 row: the width-3 checks, the negations, then the source
-- mask and its tie to the names column.
rowChecks5 :: [Integer] -> Maybe String
rowChecks5 row = case row of
  [kind, marks, names, negs, source]
    | negs < 0 -> Just "negative count"
    | source < 0 || source > sourceMax -> Just "source outside 0..15"
    | (names == 0) /= (source == 0) -> Just "names and source disagree (names == 0 iff source == 0)"
    | otherwise -> rowChecks [kind, marks, names]
  _ -> Nothing

-- | The knob table (CE.Wire.knobTable): one code, the budget.
knobsOffence :: [[Integer]] -> Maybe String
knobsOffence = knobTable "knob" "malformed knob (need [code,value])" budgetCode "unknown knob code" judge
 where
  judge _ v
    | v < 0 = Just "negative knob value"
    | otherwise = Nothing

judged :: String -> RowsReq -> B8.ByteString
judged proto req
  | wide req = judged5 proto req
  | otherwise = reply proto req (map fst sites) (split sites) (overOnly over) False
 where
  sites = [(i, row) | (i, row) <- indexed req, isSite row]
  over = overBudget (budgetOf req) (length sites)

-- | A width-5 request: erased and instructed sites judged apart. `over`
-- counts the erased sites only (tombstone/1's condition, untouched by
-- an instruction); `overInstructed` the instructed-only ones.
judged5 :: String -> RowsReq -> B8.ByteString
judged5 proto req = reply proto req (map fst sites) (split sites) (extra over instructed overI bare) False
 where
  sites = [(i, row) | (i, row) <- indexed req, erasedSite row || instructSite row]
  instructed = [i | (i, row) <- sites, not (erasedSite row)]
  over = overBudget (budgetOf req) (length sites - length instructed)
  overI = overBudget (budgetOf req) (length instructed)
  bare = length [() | (_, row) <- indexed req, avoidBare row]

-- | Over-cap: a complete degraded reply with an empty site table and
-- the condition unevaluated — a changeset the core refused to judge
-- is neither convicted nor cleared; the CLI names the degradation. A
-- width-5 request's added keys read empty, false and zero.
degraded :: String -> RowsReq -> B8.ByteString
degraded proto req = reply proto req [] (0, 0) wider True
 where
  wider = if wide req then extra False [] False 0 else overOnly False

indexed :: RowsReq -> [(Integer, [Integer])]
indexed req = zip [0 ..] (rowsOf req)

-- | The sites' label / prose split.
split :: [(Integer, [Integer])] -> (Int, Int)
split sites = (length sites - prose, prose)
 where
  prose = length [() | (_, k : _) <- sites, k == kindProse]

-- | A width-3 reply's condition: `over` alone, no added counts.
overOnly :: Bool -> ([Pair], [Pair])
overOnly over = (["over" .= over], [])

-- | A width-5 reply's condition and its added fields and counts.
extra :: Bool -> [Integer] -> Bool -> Int -> ([Pair], [Pair])
extra over instructed overI bare =
  ( ["over" .= over, "instructed" .= instructed, "overInstructed" .= overI]
  , ["instructed" .= length instructed, "avoidBare" .= bare]
  )

-- | The tombstone.result object: the site row indices in request
-- order, their label / prose split, the effective knob table echoed
-- (empty = no budget declared), and the condition fields with any
-- added counts (`overOnly` / `extra`).
reply :: String -> RowsReq -> [Integer] -> (Int, Int) -> ([Pair], [Pair]) -> Bool -> B8.ByteString
reply proto req sites (labelled, prose) (fields, counts) isDegraded =
  resultLine
    proto
    F.tombstone
    (rowsId req)
    (["sites" .= sites, "knobs" .= [[budgetCode, b] | Just b <- [budgetOf req]]] <> fields)
    (["rows" .= length (rowsOf req), "label" .= labelled, "prose" .= prose] <> counts)
    (tooLarge F.tombstone isDegraded)
