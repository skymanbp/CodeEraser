-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | The budgeted site families' shell (plan v2.36 step 5): a table of
-- candidate rows, ONE knob — code 0, the sites one changeset may carry
-- — and a reply naming the site rows, the budget echoed and whether the
-- sites exceed it. tombstone/2 minted it; cancel/1 is the second
-- family to answer so, which makes it this module's (CE.Wire's
-- promotion rule: the second copy moves the shape here). What a row is
-- and which rows are sites stays each family's.
module CE.Wire.Budget
  ( budgetCode
  , budgetOf
  , budgetReply
  , budgeted
  , overBudget
  , tierKnobs
  ) where

import CE.Wire (FamilyName, Respond, RowsReq (..), knobTable, knobbedRows, resultLine, tooLarge)
import Data.Aeson ((.=))
import Data.Aeson.Types (Pair)
import qualified Data.ByteString.Char8 as B8

-- | The one knob code: the family's `budget` — sites one changeset may
-- carry. Absent = the condition is never evaluated.
budgetCode :: Integer
budgetCode = 0

-- | The declared budget, if any (later rows win, as applyRows would).
budgetOf :: RowsReq -> Maybe Integer
budgetOf req = case [v | [c, v] <- knobsOf req, c == budgetCode] of
  [] -> Nothing
  vs -> Just (last vs)

-- | The knob table (CE.Wire.knobTable): code 0, the budget, never
-- negative; then `tiers` codes 1..tiers, one per row kind of the family
-- (cancel/1 since plan v2.36 step 7: kind k's tier at code k + 1), each
-- a tier code 0 observe, 1 warn, 2 ask, 3 deny. A family with no tier
-- knob passes 0.
budgetKnobs :: Integer -> [[Integer]] -> Maybe String
budgetKnobs tiers = knobTable "knob" "malformed knob (need [code,value])" (budgetCode + tiers) "unknown knob code" judge
 where
  judge c v
    | v < 0 = Just "negative knob value"
    | c /= budgetCode && v > 3 = Just "tier knob outside 0..3"
    | otherwise = Nothing

-- | The declared tier of each row kind, by kind (knob code k + 1);
-- Nothing for a kind the request names none for.
tierKnobs :: RowsReq -> Integer -> Maybe Integer
tierKnobs req kind = case [v | [c, v] <- knobsOf req, c == kind + 1] of
  [] -> Nothing
  vs -> Just (last vs)

-- | The changeset's condition: strictly more sites than the declared
-- budget; no budget, no condition (feed-only — `[dedup] budget`'s
-- precedent for an absent knob).
overBudget :: Maybe Integer -> Int -> Bool
overBudget budget sites = maybe False (\b -> toInteger sites > b) budget

-- | A budgeted family's responder: the shared knobbed cascade
-- (CE.Wire.knobbedRows) with the budget's knob contract and `tiers`
-- tier knobs (0: the budget alone).
budgeted ::
  FamilyName ->
  Integer ->
  Integer ->
  (RowsReq -> Int -> [Integer] -> Maybe String) ->
  (String -> RowsReq -> B8.ByteString) ->
  (String -> RowsReq -> B8.ByteString) ->
  Respond
budgeted name cap tiers rowShape = knobbedRows name cap rowShape (budgetKnobs tiers)

-- | The `<name>.result` line from the family's answer — the site row
-- indices in request order, its condition fields, its counts: the
-- sites, the effective knob table echoed (the budget, empty = none
-- declared, then each tier knob), the fields, and `rows` beside the
-- counts.
budgetReply :: FamilyName -> String -> RowsReq -> ([Integer], [Pair], [Pair]) -> Bool -> B8.ByteString
budgetReply name proto req (sites, fields, counts) isDegraded =
  resultLine
    proto
    name
    (rowsId req)
    (["sites" .= sites, "knobs" .= ([[budgetCode, b] | Just b <- [budgetOf req]] <> [k | k@[c, _] <- knobsOf req, c /= budgetCode])] <> fields)
    (("rows" .= length (rowsOf req)) : counts)
    (tooLarge name isDegraded)
