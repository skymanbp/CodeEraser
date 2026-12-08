-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | The cancel family's battery (plan v2.36 step 5): each kind's floor
-- against its truth table, a mixed request's sites and per-kind counts,
-- the budget boundary and its absence, the degraded face, and the
-- refusal table — every contract the core states, by name.
module CancelProps (battery) where

import CE.Cancel (respond)
import CE.Cancel.Cost (cancelRowCap, commentedMinLine, commentedMinTokens, isSite, shellMinTokens)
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
    , "a mixed request names its sites and counts each kind"
    , "without a budget there is no condition; the boundary is strict"
    , "an over-cap request degrades to an empty table, condition unevaluated"
    , "every refusal names its offender"
    ]
    [commentedFloors, shellFloors, mixed, budgets, degradedFace, refusals]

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

mixed :: Bool
mixed =
  fieldsOf respond (budget 1 (req (rowsOf "0,9,2,0,4 4,3,2,1,0 4,2,1,1,2 0,2,1,0,2"))) ["sites", "counts", "over"]
    == Just
      [ Just (toJSON [0, 2 :: Integer])
      , Just (object ["rows" .= (4 :: Int), "commented" .= (1 :: Int), "shell" .= (1 :: Int)])
      , Just (Bool True)
      ]

budgets :: Bool
budgets =
  over (req rows) == Just [Just (Bool False), Just (toJSON ([] :: [[Integer]]))]
    && over (budget 2 (req rows)) == Just [Just (Bool False), Just (toJSON [[0, 2 :: Integer]])]
    && over (budget 1 (req rows)) == Just [Just (Bool True), Just (toJSON [[0, 1 :: Integer]])]
 where
  rows = rowsOf "0,9,2,0,4 4,9,2,1,0"
  over r = fieldsOf respond r ["over", "knobs"]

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
    , object ["rows" .= length past, "commented" .= zero, "shell" .= zero]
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
    "1,9,2,0,4 | row 0: kind 1 is not judged by cancel/1 (kinds 0 and 4)\n\
    \0,9,2,0,4 3,9,2,0,4 | row 1: kind 3 is not judged by cancel/1\n\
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
    \knob 1,5 | knob 0: unknown knob code\n\
    \knob 0,-1 | knob 0: negative knob value"
