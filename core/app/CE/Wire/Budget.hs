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

-- | The knob table (CE.Wire.knobTable): one code, the budget, never
-- negative.
budgetKnobs :: [[Integer]] -> Maybe String
budgetKnobs = knobTable "knob" "malformed knob (need [code,value])" budgetCode "unknown knob code" judge
 where
  judge _ v
    | v < 0 = Just "negative knob value"
    | otherwise = Nothing

-- | The changeset's condition: strictly more sites than the declared
-- budget; no budget, no condition (feed-only — `[dedup] budget`'s
-- precedent for an absent knob).
overBudget :: Maybe Integer -> Int -> Bool
overBudget budget sites = maybe False (\b -> toInteger sites > b) budget

-- | A budgeted family's responder: the shared knobbed cascade
-- (CE.Wire.knobbedRows) with the budget's knob contract.
budgeted ::
  FamilyName ->
  Integer ->
  (RowsReq -> Int -> [Integer] -> Maybe String) ->
  (String -> RowsReq -> B8.ByteString) ->
  (String -> RowsReq -> B8.ByteString) ->
  Respond
budgeted name cap rowShape = knobbedRows name cap rowShape budgetKnobs

-- | The `<name>.result` line from the family's answer — the site row
-- indices in request order, its condition fields, its counts: the
-- sites, the effective knob table echoed (empty = no budget declared),
-- the fields, and `rows` beside the counts.
budgetReply :: FamilyName -> String -> RowsReq -> ([Integer], [Pair], [Pair]) -> Bool -> B8.ByteString
budgetReply name proto req (sites, fields, counts) isDegraded =
  resultLine
    proto
    name
    (rowsId req)
    (["sites" .= sites, "knobs" .= [[budgetCode, b] | Just b <- [budgetOf req]]] <> fields)
    (("rows" .= length (rowsOf req)) : counts)
    (tooLarge name isDegraded)
