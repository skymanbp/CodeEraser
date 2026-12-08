-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | cancel.request handler (plan v2.36 step 5): the cancel family —
-- code a change left in place but disabled. Rust measures every
-- candidate a changeset wrote and sends one row per candidate,
-- `[kind, tokens, old, new, extra]` (CE.Cancel.Cost names each kind's
-- columns); this module says which rows are sites, counts them per
-- kind and judges the budget. Names, paths and text never cross the
-- wire (§5.9.2) — row index is identity and Rust re-labels on return.
-- One knob, code 0 = the budget; absent = feed-only, the condition is
-- never evaluated (CE.Wire.Budget, shared with tombstone/2).
module CE.Cancel (kindNames, respond) where

import CE.Cancel.Cost
import CE.Wire (Respond, RowsReq (..), rowCheck)
import CE.Wire.Budget (budgetOf, budgetReply, budgeted, overBudget)
import qualified CE.Wire.Families as F
import Data.Aeson ((.=))
import qualified Data.Aeson.Key as Key
import Data.Bits (testBit)
import qualified Data.ByteString.Char8 as B8

-- | The judged kinds by name, as a site names its kind and as the
-- reply's per-kind counts are keyed.
kindNames :: [(Integer, String)]
kindNames = [(kindCommented, "commented"), (kindShell, "shell")]

respond :: Respond
respond = budgeted F.cancel cancelRowCap (const rowShape) degraded judged

rowShape :: Int -> [Integer] -> Maybe String
rowShape = rowCheck "row" "malformed row (need [kind,tokens,old,new,extra])" 5 rowChecks

-- | One row's contract: a judged kind, counts that are counts, and the
-- columns each kind fixes.
rowChecks :: [Integer] -> Maybe String
rowChecks row = case row of
  [kind, tokens, old, new, extra]
    | kind < 0 || kind > kindShell -> Just "kind outside 0..4"
    | kind `notElem` acceptedKinds -> Just ("kind " <> show kind <> " is not judged by cancel/1 (kinds 0 and 4)")
    | any (< 0) [tokens, old, new, extra] -> Just "negative count"
    | kind == kindCommented -> commented tokens old new extra
    | otherwise -> shell old new extra
  _ -> Nothing

-- | A commented run matches at least one line, and no line of it holds
-- more tokens than the run.
commented :: Integer -> Integer -> Integer -> Integer -> Maybe String
commented tokens old new extra
  | old + new == 0 = Just "a commented row matches no line"
  | extra > tokens = Just "extra above tokens"
  | otherwise = Nothing

-- | A shell row's extra bits, then its counts: a parameter row is one
-- parameter on both sides and no raiser; a body row has at most one
-- statement after and no fixed-signature bit.
shell :: Integer -> Integer -> Integer -> Maybe String
shell old new extra
  | extra > extraMax = Just "extra outside 0..7"
  | testBit extra bitParam && (old, new) /= (1, 1) = Just "a parameter row has old = new = 1"
  | testBit extra bitParam && testBit extra bitRaiser = Just "a parameter row carries no raiser"
  | not (testBit extra bitParam) && testBit extra bitFixed = Just "a body row carries no fixed signature"
  | not (testBit extra bitParam) && new > 1 = Just "a hollowed body has at most one statement"
  | otherwise = Nothing

judged :: String -> RowsReq -> B8.ByteString
judged proto req = reply proto req sites (overBudget (budgetOf req) (length sites)) False
 where
  sites = [(i, kind) | (i, row@(kind : _)) <- zip [0 ..] (rowsOf req), isSite row]

-- | Over-cap: a complete degraded reply with an empty site table and
-- the condition unevaluated — neither convicted nor cleared.
degraded :: String -> RowsReq -> B8.ByteString
degraded proto req = reply proto req [] False True

-- | The cancel.result object (CE.Wire.Budget.budgetReply): the site
-- indices, `over`, and the site count of each judged kind.
reply :: String -> RowsReq -> [(Integer, Integer)] -> Bool -> Bool -> B8.ByteString
reply proto req sites over =
  budgetReply F.cancel proto req (map fst sites, ["over" .= over], map count kindNames)
 where
  count (code, name) = Key.fromString name .= length [() | (_, k) <- sites, k == code]
