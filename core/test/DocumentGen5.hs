-- | The seeded requests of step 5's two sentence families (plan v2.32
-- step 5): two hundred guard requests — one to four rules speaking,
-- each rule's integers drawn, the probe matches and tombstone places
-- they slice from fixed pools — and two hundred audit requests over
-- the three faces, every leg present or absent, judged or degraded,
-- whole or partial, with or without instructed sites (plan v2.36
-- step 3: guard rule 6, the audit's `instructed` row), and the cancel
-- class's fixed requests (plan v2.36 steps 5 and 6: guard rule 7 per
-- kind, all five, the audit's `cancel` row blocking with every kind's
-- reason, observed and degraded); drawn by the
-- flow reference's generator, as
-- DocumentGen and DocumentGen4 draw the document families'.
module DocumentGen5 (requests5, stopped) where

import Control.Monad (forM, replicateM)
import Data.Aeson (Value)
import DocumentGen (docRequest, num, seededBy)
import ReferenceFlowGen (G, rand)

requests5 :: String -> [Value]
requests5 fam
  | fam == "guard" = seededBy 6151 29 guard <> [cancelSaid k | k <- [0 .. 4]]
  | otherwise = seededBy 6151 29 audit <> map (warned 0) [1, 2, 3] <> [warned 1 1] <> map cancelled [0, 1, 2] <> map stopped [0 .. 5]

-- | A guard request whose cancel rule speaks for kind `k`, two sites
-- shown, its places in the optional `cancel_places` table.
cancelSaid :: Integer -> Value
cancelSaid k =
  docRequest
    "guard"
    [("files", 0), ("matches", 0), ("places", 2), ("units", 0), ("errors", 0)]
    [("say", []), ("matches", []), ("places", []), ("cancel_say", [[k, 2, 0, 1, 0, 2]]), ("cancel_places", [[0, 3], [1, 7]])]
    []
    Nothing

-- | A precommit request whose cancel leg is judged and blocks under
-- deny (`v` 0, every kind's reason), is judged under observe and
-- partial (1), or degraded (2).
cancelled :: Integer -> Value
cancelled v =
  staged 1 2 [("tomb", []), ("places", []), ("cancel", [row]), ("cancel_places", shown)]
 where
  shown = [[0, 2, 0], [1, 5, 4], [0, 7, 1], [1, 9, 2], [0, 11, 3]]
  row = case v of
    0 -> [1, 5, 1, 1, 1, 1, 1, 0, 3, 1, 0, 0]
    1 -> [1, 2, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0]
    _ -> [2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0]

-- | The Stop face's voice (plan v2.36 step 7): the summary alone (`v`
-- 0), an all-zero summary that says nothing (1), the cancel leg's warn
-- group speaking — kind 0 at deny short of a block, kind 2 at warn —
-- beside the summary (2), the deny group blocking with the summary
-- riding the reason (3), and the duplicate count's two other states:
-- every convicted block past the work bound (4), unread (5).
stopped :: Integer -> Value
stopped v = staged 0 2 ([("stop", [summary]), ("tomb", []), ("places", [])] <> legs)
 where
  shown = [[0, 2, 0], [1, 5, 2]]
  summary = case v of
    0 -> [3, 1, 0, 0]
    1 -> [0, 0, 0, 0]
    4 -> [0, 0, 2, 1]
    5 -> [1, 0, 3, 2]
    _ -> [2, 0, 1, 0]
  -- kind 0 at deny, kind 2 at warn (2) or deny (3); overWarn, overDeny
  legs = case v of
    2 -> judged 1 [3, 4, 1, 4, 4, 1, 0]
    3 -> judged 0 [3, 4, 3, 4, 4, 1, 1]
    _ -> []
  judged over tiers = [("cancel", [[1, 2, 1, 0, 1, 0, 0, over, 3, 1, 0, 0]]), ("cancel_tiers", [tiers]), ("cancel_places", shown)]

-- | A commitmsg request whose instructed sites warn, one per kind (1
-- remove, 2 avoid, 3 both): a judged leg under the deny tier, whole,
-- with `overInstructed` — the warning every kind word must reach; with
-- `over` 1 the commit is refused too, and both lines print.
warned :: Integer -> Integer -> Value
warned over k =
  staged 2 1 [("tomb", [[1, 1, 0, 1, 0, 0, 3, over, 0, 0]]), ("places", [[0, 3, 2]]), ("instructed", [[1, k, 1]])]

-- | A git-hook face's request (`face` 1 precommit, 2 commitmsg) over one
-- staged file, no duplicate, `places` place files, and its leg tables.
staged :: Integer -> Integer -> [(String, [[Integer]])] -> Value
staged face places legs =
  docRequest
    "audit"
    [("blocks", 0), ("places", places), ("errors", 0)]
    ([("net", [[1]]), ("dups", [[0, 0]]), ("blocks", [])] <> legs)
    (zip (words "face git unreadable mounted mode changed") [face, 1, 0, 0, 0, 1])
    Nothing

guard :: G Value
guard = do
  n <- (+ 1) <$> rand 4
  say <- replicateM n (rand 7 >>= rule)
  matches <- forM [0 .. 5] (\k -> (\s l t -> [k, s + 1, s + 1 + l, t + 50]) <$> num 400 <*> num 30 <*> num 300)
  places <- pool 6
  pure $
    docRequest
      "guard"
      [("files", 3), ("matches", 6), ("places", 6), ("units", 2), ("errors", 1)]
      [("say", say), ("matches", matches), ("places", places)]
      []
      Nothing
 where
  -- a slice [first, count] of a pool of six, three shown at most
  slice = do
    a <- num 4
    c <- num 3
    pure (a, min c (6 - a))
  rule :: Int -> G [Integer]
  rule r = case r of
    0 -> (\f g (a, c) -> [0, f, g + 1, a, c + 1, 0, 0]) <$> num 3 <*> num 9 <*> slice
    1 -> (\f l x fence -> [1, f, 751 + l, 750 + x, fence, 0, 0]) <$> num 3 <*> num 900 <*> num 2 <*> num 3
    2 -> (\f l p -> [2, f, 300 + l, p, 300, 750, 0]) <$> num 3 <*> num 450 <*> num 1000
    3 -> (\s b fence (a, c) -> [3, s + 1, b, fence, a, c + 1, 0]) <$> num 9 <*> num 4 <*> num 3 <*> slice
    4 -> (\f v u k l -> [4, f, v + 1, u, k, l + 1, 0]) <$> num 3 <*> num 4 <*> num 2 <*> num 4 <*> num 300
    6 -> (\s k (a, c) -> [6, s + 1, k + 1, a, c + 1, 0, 0]) <$> num 9 <*> num 3 <*> slice
    _ -> pure [5, 0, 0, 0, 0, 0, 0]

-- | Tombstone places [i, line, kind], one per slot.
pool :: Integer -> G [[Integer]]
pool n = forM [0 .. n - 1] (\i -> (\l k -> [i, l + 1, k]) <$> num 200 <*> num 3)

audit :: G Value
audit = do
  face <- num 3
  git <- (\x -> if x == 0 then 0 else 1) <$> rand 6
  unreadable <- if face == 2 then (\x -> if x == 0 then 1 else 0) <$> rand 6 else pure 0
  mounted <- if face == 0 then num 2 else pure 0
  mode <- num 4
  changed <- num 9
  net <- (\x -> [[x - 40]]) <$> num 80
  dups <- rand 4 >>= \x -> if x /= 0 then (\c f -> [[c, f]]) <$> num 4 <*> num 2 else pure []
  blocks <- forM [0 .. 2] (\k -> (\s l t -> [k, s + 1, s + 1 + l, s + 9, s + 9 + l, t + 50]) <$> num 300 <*> num 20 <*> num 200)
  tomb <- rand 4 >>= \x -> if x /= 0 then (: []) <$> leg else pure []
  places <- pool 3
  instructed <- rand 3 >>= \x -> if x /= 0 then (\c k o -> [[c, k, o]]) <$> num 3 <*> num 4 <*> num 2 else pure []
  pure $
    docRequest
      "audit"
      [("blocks", 3), ("places", 3), ("errors", 1)]
      ([("net", net), ("dups", dups), ("blocks", blocks), ("tomb", tomb), ("places", places)] <> [("instructed", instructed) | not (null instructed)])
      (zip (words "face git unreadable mounted mode changed") [face, git, unreadable, mounted, mode, changed])
      Nothing
 where
  -- [state, sites, label, prose, erased, budget, tier, over, unread, bounded]
  leg = do
    state <- (+ 1) <$> num 2
    sites <- num 4
    label <- num (fromInteger sites + 1)
    erased <- num 6
    budget <- num 3
    tier <- (\x -> if x < 2 then 3 else x - 2) <$> num 5
    over <- num 2
    unread <- (\x -> if x == 0 then 1 else 0) <$> rand 3
    bounded <- (\x -> if x == 0 then 2 else 0) <$> rand 4
    pure [state, sites, label, sites - label, erased, budget, tier, over, unread, bounded]
