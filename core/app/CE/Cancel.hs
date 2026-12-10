-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | cancel.request handler (plan v2.36 steps 5 and 6): the cancel family —
-- code a change left in place but disabled. Rust measures every
-- candidate a changeset wrote and sends one row per candidate,
-- `[kind, tokens, old, new, extra]` (CE.Cancel.Cost names each kind's
-- columns); this module says which rows are sites, counts them per
-- kind and judges the budget. Names, paths and text never cross the
-- wire (§5.9.2) — row index is identity and Rust re-labels on return.
-- Knob code 0 = the budget; absent = feed-only, the condition is never
-- evaluated (CE.Wire.Budget, shared with tombstone/2). Since plan v2.36
-- step 7 codes 1..5 carry each kind's tier (kind k at code k + 1: 0
-- observe, 1 warn, 2 ask, 3 deny; an off kind is not measured, so it
-- has no row and needs no code), and the reply judges the budget per
-- tier group: `overDeny` when the sites of the deny kinds exceed it,
-- `overWarn` when the sites of the kinds at warn or above do. A site of
-- an observe kind, or of a kind with no tier knob, is recorded and
-- counted in `over` alone — a warn kind never helps a block.
module CE.Cancel (kindNames, respond) where

import CE.Cancel.Cost
import CE.Wire (Respond, RowsReq (..), rowCheck, topCode)
import CE.Wire.Budget (budgetOf, budgetReply, budgeted, overBudget, tierKnobs)
import qualified CE.Wire.Families as F
import Data.Aeson ((.=))
import qualified Data.Aeson.Key as Key
import Data.Bits (testBit)
import qualified Data.ByteString.Char8 as B8

-- | The judged kinds by name, as a site names its kind and as the
-- reply's per-kind counts are keyed.
kindNames :: [(Integer, String)]
kindNames =
  [ (kindCommented, "commented")
  , (kindSwitched, "switched")
  , (kindOverridden, "overridden")
  , (kindInverse, "inverse")
  , (kindShell, "shell")
  ]

respond :: Respond
respond = budgeted F.cancel cancelRowCap (topCode kindNames + 1) (const rowShape) degraded judged

rowShape :: Int -> [Integer] -> Maybe String
rowShape = rowCheck "row" "malformed row (need [kind,tokens,old,new,extra])" 5 rowChecks

-- | One row's contract: a judged kind, counts that are counts, and the
-- columns each kind fixes.
rowChecks :: [Integer] -> Maybe String
rowChecks row = case row of
  [kind, tokens, old, new, extra]
    | kind < 0 || kind > kindShell -> Just "kind outside 0..4"
    | any (< 0) [tokens, old, new, extra] -> Just "negative count"
    | kind == kindCommented -> commented tokens old new extra
    | kind == kindShell -> shell old new extra
    | extra > 1 -> Just "extra outside 0..1"
    | kind == kindSwitched -> switched old
    | kind == kindOverridden -> overridden old
    | otherwise -> inverse old new
  _ -> Nothing

-- | A switch turns off at least one kept code line.
switched :: Integer -> Maybe String
switched old
  | old == 0 = Just "a switched row holds no kept line"
  | otherwise = Nothing

-- | An overridden row names one kept statement or unit.
overridden :: Integer -> Maybe String
overridden old
  | old /= 1 = Just "an overridden row has old = 1"
  | otherwise = Nothing

-- | An inverse row is a pair: its two halves stand on kept or added
-- lines.
inverse :: Integer -> Integer -> Maybe String
inverse old new
  | old + new /= 2 = Just "an inverse row has old + new = 2"
  | otherwise = Nothing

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
judged proto req = reply proto req sites (map over [Nothing, Just 1, Just 3]) False
 where
  sites = [(i, kind) | (i, row@(kind : _)) <- zip [0 ..] (rowsOf req), isSite row]
  over floor' = overBudget (budgetOf req) (length (filter (inGroup floor' . snd) sites))
  inGroup Nothing _ = True
  inGroup (Just t) kind = maybe False (>= t) (tierKnobs req kind)

-- | Over-cap: a complete degraded reply with an empty site table and
-- the condition unevaluated — neither convicted nor cleared.
degraded :: String -> RowsReq -> B8.ByteString
degraded proto req = reply proto req [] [False, False, False] True

-- | The cancel.result object (CE.Wire.Budget.budgetReply): the site
-- indices, `over` (every site), `overWarn` and `overDeny` (the tier
-- groups'), and the site count of each judged kind.
reply :: String -> RowsReq -> [(Integer, Integer)] -> [Bool] -> Bool -> B8.ByteString
reply proto req sites overs =
  budgetReply F.cancel proto req (map fst sites, zipWith (.=) ["over", "overWarn", "overDeny"] overs, map count kindNames)
 where
  count (code, name) = Key.fromString name .= length [() | (_, k) <- sites, k == code]
