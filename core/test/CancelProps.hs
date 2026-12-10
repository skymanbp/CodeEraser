-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | The cancel family's battery (plan v2.36 steps 5 and 6): each kind's floor
-- against its truth table, a mixed request's sites and per-kind counts,
-- the budget boundary and its absence, the degraded face, and the
-- refusal table — every contract the core states, by name.
module CancelProps (battery) where

import CE.Cancel (respond)
import CE.Cancel.Cost (
  cancelRowCap,
  commentedMinLine,
  commentedMinTokens,
  inverseMinTokens,
  isSite,
  shellMinTokens,
  switchedMinTokens,
 )
import Data.Aeson
import WireHarness (fieldsOf, refusedBy, rowsRequest, runLegs, setKey)

req :: [[Integer]] -> Value
req = rowsRequest "10.2.0" "cancel.request"

budget :: Integer -> Value -> Value
budget b = setKey "knobs" (toJSON [[0, b]])

-- | Space-separated rows, each a comma word of integers.
rowsOf :: String -> [[Integer]]
rowsOf = map (\w -> read ("[" ++ w ++ "]")) . words

battery :: IO Bool
battery =
  runLegs
    [ "commented rows meet both floors"
    , "shell body rows meet their floor, parameter rows their contract"
    , "switched, overridden and inverse rows meet their floors"
    , "a mixed request names its sites and counts each kind"
    , "without a budget there is no condition; the boundary is strict"
    , "the budget is judged per tier group; a warn kind never helps a block"
    , "an over-cap request degrades to an empty table, condition unevaluated"
    , "every refusal names its offender"
    ]
    [commentedFloors, shellFloors, stepSixFloors, mixed, budgets, tierGroups, degradedFace, refusals]

commentedFloors :: Bool
commentedFloors =
  (commentedMinTokens, commentedMinLine) == (4, 3)
    && map isSite (rowsOf "0,4,1,0,3 0,3,1,0,3 0,9,0,3,2 0,4,0,1,4 0,40,10,0,3")
      == [True, False, False, True, True]

shellFloors :: Bool
shellFloors =
  shellMinTokens == 8
    && map isSite (rowsOf "4,8,2,1,0 4,7,2,1,0 4,30,5,0,4 4,1,1,1,2 4,5,1,1,3 4,0,1,1,2")
      == [True, False, True, True, False, False]

-- | Kind 1 needs a kept line and its floor; kind 2 a kept statement or
-- unit and a later one, a replaced definition also the shell floor;
-- kind 3 an added half.
stepSixFloors :: Bool
stepSixFloors =
  (switchedMinTokens, inverseMinTokens) == (2, 1)
    && map isSite (rowsOf "1,2,1,0,0 1,1,1,0,0 1,9,3,2,1 2,3,1,1,0 2,3,1,0,0 2,8,1,1,1 2,7,1,1,1")
      == [True, False, True, True, False, True, False]
    && map isSite (rowsOf "3,1,1,1,0 3,1,2,0,0 3,4,0,2,1 3,0,1,1,1")
      == [True, False, True, False]

-- | Every kind's count is keyed by its name, zeros kept.
counted :: Int -> [Int] -> Value
counted rows ns = object (("rows" .= rows) : zipWith (.=) ["commented", "switched", "overridden", "inverse", "shell"] ns)

mixed :: Bool
mixed =
  fieldsOf respond (budget 1 (req (rowsOf "0,9,2,0,4 4,3,2,1,0 4,2,1,1,2 0,2,1,0,2"))) ["sites", "counts", "over"]
    == Just
      [ Just (toJSON [0, 2 :: Integer])
      , Just (counted 4 [1, 0, 0, 0, 1])
      , Just (Bool True)
      ]
    && fieldsOf respond (req (rowsOf "1,4,2,0,0 2,9,1,1,1 3,2,1,1,1 4,9,2,1,0")) ["sites", "counts"]
      == Just [Just (toJSON [0, 1, 2, 3 :: Integer]), Just (counted 4 [0, 1, 1, 1, 1])]

budgets :: Bool
budgets =
  over (req rows) == Just [Just (Bool False), Just (toJSON ([] :: [[Integer]]))]
    && over (budget 2 (req rows)) == Just [Just (Bool False), Just (toJSON [[0, 2 :: Integer]])]
    && over (budget 1 (req rows)) == Just [Just (Bool True), Just (toJSON [[0, 1 :: Integer]])]
 where
  rows = rowsOf "0,9,2,0,4 4,9,2,1,0"
  over r = fieldsOf respond r ["over", "knobs"]

-- | Plan v2.36 step 7: knob k + 1 is kind k's tier (0 observe, 1 warn,
-- 2 ask, 3 deny). Three sites, kinds 0, 2 and 4, budget 1: all three at
-- deny, or kinds 0 and 2 at deny and kind 4 with no knob, block; kinds 2
-- and 4 at warn leave the deny group one site, within the budget, while
-- the warn group's three exceed it; every kind at observe, or kinds
-- with no knob, count in `over` alone.
-- One line per request: the tier knobs, then `=` and the expected
-- over / overWarn / overDeny as T or F.
tierGroups :: Bool
tierGroups = all held (lines table)
 where
  table = "1,3 3,3 5,3 = TTT\n1,3 3,1 5,1 = TTF\n1,0 3,0 5,0 = TFF\n1,3 3,3 = TTT\n1,3 = TFF"
  held line = case break (== "=") (words line) of
    (knobs, ["=", want]) -> groups (rowsOf (unwords knobs)) == Just [Just (Bool (c == 'T')) | c <- want]
    _ -> False
  rows = rowsOf "0,9,2,0,4 2,3,1,1,0 4,9,2,1,0"
  groups :: [[Integer]] -> Maybe [Maybe Value]
  groups ts = fieldsOf respond (setKey "knobs" (toJSON ([0, 1] : ts)) (req rows)) ["over", "overWarn", "overDeny"]

-- | One row past the cap: the reason named, no site, zero per kind,
-- the condition unevaluated even under a budget of zero.
degradedFace :: Bool
degradedFace = fieldsOf respond (budget 0 (req past)) keys == Just (map Just answer)
 where
  past = replicate (fromInteger cancelRowCap + 1) [4, 9, 2, 1, 4]
  keys = ["degraded", "reason", "sites", "counts", "over"]
  zero = 0 :: Int
  answer =
    [ Bool True
    , "cancel_too_large"
    , toJSON ([] :: [Integer])
    , counted (length past) (replicate 5 zero)
    , Bool False
    ]

-- | `rows | the refusal it meets`, one request per line; a `knob` line
-- sends the row `0,9,2,0,4` under that knob table instead. Each refusal
-- is read as refusedBy reads it: the core's text contains it.
refusals :: Bool
refusals = all refused (lines table)
 where
  refused line = case break (== '|') line of
    (rows, '|' : why) -> refusedBy respond (request (words rows)) (trim why)
    _ -> False
  request ["knob", k] = setKey "knobs" (toJSON (rowsOf k)) (req (rowsOf "0,9,2,0,4"))
  request ws = req (rowsOf (unwords ws))
  trim = dropWhile (== ' ')
  table =
    "1,9,0,0,0 | row 0: a switched row holds no kept line\n\
    \1,9,1,0,2 | row 0: extra outside 0..1\n\
    \0,9,2,0,4 2,9,2,1,0 | row 1: an overridden row has old = 1\n\
    \3,9,1,0,1 | row 0: an inverse row has old + new = 2\n\
    \5,9,2,0,4 | row 0: kind outside 0..4\n\
    \0,9,-2,0,4 | row 0: negative count\n\
    \0,9,0,0,4 | row 0: a commented row matches no line\n\
    \0,3,1,0,4 | row 0: extra above tokens\n\
    \4,9,2,1,8 | row 0: extra outside 0..7\n\
    \4,2,1,0,2 | row 0: a parameter row has old = new = 1\n\
    \4,2,1,1,6 | row 0: a parameter row carries no raiser\n\
    \4,9,2,1,1 | row 0: a body row carries no fixed signature\n\
    \4,9,2,2,0 | row 0: a hollowed body has at most one statement\n\
    \0,9,2,0 | row 0: malformed row (need [kind,tokens,old,new,extra])\n\
    \knob 6,1 | knob 0: unknown knob code\n\
    \knob 1,4 | knob 0: tier knob outside 0..3\n\
    \knob 0,-1 | knob 0: negative knob value"
