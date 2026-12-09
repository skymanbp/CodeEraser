-- | Reachability over a unit's control-flow graph (design booklet
-- §5.2): the statements no path from the entry visits, reported as
-- maximal runs of consecutive seqs — a pre-order numbering makes an
-- unreachable statement's whole subtree one run, so an if that
-- follows a return is one finding, not one per line of it.
module CE.Flow.Reach (reachable, runs) where

import CE.Flow.Cfg (Cfg (..))
import qualified Data.IntMap.Strict as IM
import qualified Data.IntSet as IS
import Data.Maybe (mapMaybe)

-- | Every node a path from the entry visits: a breadth-first walk
-- whose queue is a front list and a reversed back list, so a step
-- costs its own successors, never the queue's length.
reachable :: Cfg -> IS.IntSet
reachable g = go (IS.singleton (entry g)) [entry g] []
 where
  go seen [] [] = seen
  go seen [] back = go seen (reverse back) []
  go seen (node : front) back = go (foldr IS.insert seen fresh) front (reverse fresh <> back)
   where
    fresh = filter (`IS.notMember` seen) (IM.findWithDefault [] node (succs g))

-- | The maximal runs `(first, last)` of statement seqs below `n` that
-- the set does not contain, ascending, each trimmed of the statements
-- `synthetic` names at both ends (they stand for no source text); a
-- run left empty is no run, and a synthetic statement inside a run
-- stays inside it.
runs :: (Int -> Bool) -> Int -> IS.IntSet -> [(Int, Int)]
runs synthetic n seen = mapMaybe trim (go [s | s <- [0 .. n - 1], IS.notMember s seen])
 where
  trim (a, b) = case (filter real [a .. b], filter real [b, b - 1 .. a]) of
    (first : _, final : _) -> Just (first, final)
    _ -> Nothing
  real = not . synthetic
  go [] = []
  go (s : rest) = let (more, others) = span' s rest in (s, s + length more) : go others
  span' s = spanFrom (s + 1)
  spanFrom _ [] = ([], [])
  spanFrom expect (x : xs)
    | x == expect = let (a, b) = spanFrom (expect + 1) xs in (x : a, b)
    | otherwise = ([], x : xs)
