-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | The PreToolUse guard's sentences as a document family (plan v2.32
-- step 5; design booklet docs/reference/authority-track.md §6): the
-- guard has no report document — its `document` is `{}` — only the
-- sentences it writes as a decision's reason, one line per rule that
-- spoke, in the order the hook gathered them (the hook joins them and
-- picks the decision tier; the tier is the hook's). Every rule's
-- integers ride one `say` row, its strings as references: the path the
-- write names, the probe's matched files, the tombstone sites' files,
-- the flow finding's unit, the config error.
module CE.Guard.Document (doc) where

import CE.Document.Contract
import CE.Document.Read (Say, spoken)
import qualified CE.Flow.Document as Flow
import qualified CE.Cancel as Cancel
import CE.Text
import qualified CE.Text.Guard as T
import CE.Tombstone (kindNames)
import CE.Wire (intTop, label)
import Data.Aeson (Value, object)
import Data.Foldable (asum)

doc :: DocFamily
doc = spoken T.catalogue lines' (\_ _ -> False) (docFamily "guard" "" statement checked (const (object [])) [])

-- | A `say` row is [rule, a, b, c, d, e, f]: rule 0 duplicate [file,
-- regions, first match, matches shown], 1 over the hard budget [file,
-- lines, cap, fence, before, kind] (kind 0 a crossing of an existing
-- file, 1 a growth of a file already past the line, 2 the size before
-- unread, 3 a crossing by a file the write creates), 2 the graded zone [file, lines, permille, soft,
-- cap], 3 tombstone [sites, budget, fence, first place, places shown],
-- 4 a new flow finding [file, novel, unit, kind, line], 5 an
-- unreadable ce.toml [error], 6 tombstone sites only an instruction
-- made (plan v2.36 step 3) [sites, kinds (1 remove, 2 avoid, 3 both),
-- first place, places shown]; unused columns 0. A fence is 0 none, 1
-- the config drifted from its baseline, 2 the baseline unreadable. A
-- match row is [k, start, end, tokens], a place row [i, line, kind].
-- The cancel class (plan v2.36 step 5) speaks through two optional
-- tables, after every `say` line (the hook gathers it last): a
-- `cancel_say` row per kind with sites [kind (CE.Cancel's kindNames),
-- sites, budget, fence, first cancel place, cancel places shown], a
-- `cancel_places` row [i, line] whose file rides the `places` range and
-- the `place_file` class — a request without the class is the request
-- it was, and stays one when both tables are left out.
statement :: String
statement =
  "range files\nrange matches\nrange places\nrange units\nrange errors\n\
  \rows say 7 judged - - - - - - -\n\
  \rows matches 4 judged matches - - -\nrows places 3 judged places - -\n\
  \rows cancel_say 6 judged - - - - - -\nrows cancel_places 2 judged places -\n\
  \optional cancel_say cancel_places\n\
  \ref file files\nref match_file matches\nref place_file places\nref unit units\nref error errors\n"

checked :: DocReq -> Maybe String
checked req =
  asum
    [ codes req "say" 0 0 6
    , codes req "places" 2 0 (toInteger (length kindNames) - 1)
    , asum (zipWith row [0 :: Int ..] (rows req "say"))
    , asum (zipWith cancelRow [0 :: Int ..] (rows req "cancel_say"))
    ]
 where
  row i r = case r of
    [0, f, _, a, n, _, _] -> asum [inside "files" f, span' "matches" a n]
    [1, f, _, _, fence, b, k] -> asum [inside "files" f, fenced fence, named "not a budget kind" (if b < 0 || k < 0 || k > 3 then Just (show k) else Nothing)]
    [2, f, _, _, _, _, _] -> inside "files" f
    [3, _, _, fence, a, n, _] -> asum [fenced fence, span' "places" a n]
    [4, f, _, u, k, _, _] -> asum [inside "files" f, inside "units" u, if k < 0 || k >= toInteger (length Flow.kindTable) then Just "kind" else Nothing]
    [5, e, _, _, _, _, _] -> inside "errors" e
    [6, _, k, a, n, _, _] -> asum [named "not an instruction kind" (instructionKind k), span' "places" a n]
    _ -> Nothing
   where
    named what = fmap (\w -> label "say" i <> what <> " " <> w)
    inside u x = named "out of range" (if x < 0 || x >= range req u then Just u else Nothing)
    span' u a n = named "out of range" (if a < 0 || n < 0 || a + n > range req u || a + n > intTop then Just u else Nothing)
    fenced fence = named "not a fence" (if fence < 0 || fence > 2 then Just (show fence) else Nothing)
  cancelRow i r = case r of
    [k, _, _, fence, a, n]
      | k `notElem` map fst Cancel.kindNames -> Just (label "cancel_say" i <> "not a cancel kind " <> show k)
      | fence < 0 || fence > 2 -> Just (label "cancel_say" i <> "not a fence " <> show fence)
      | a < 0 || n < 0 || a + n > toInteger (length (rows req "cancel_places")) -> Just (label "cancel_say" i <> "out of range cancel_places")
    _ -> Nothing

-- | Rule 6's kinds column off 1..3 (1 remove, 2 avoid, 3 both), named.
instructionKind :: Integer -> Maybe String
instructionKind k = if k < 1 || k > 3 then Just (show k) else Nothing

lines' :: Say -> Value -> DocReq -> [Line]
lines' say _ req = map (line 0 . sentence) (rows req "say") <> map (line 0 . cancelled) (rows req "cancel_say")
 where
  file f = R (ref "file" [f])
  slice t a n = take (fromInteger n) (drop (fromInteger a) (rows req t))
  note fence = case fence of
    1 -> say "note" [P (say "drifted" [])]
    2 -> say "note" [P (say "baseline_unreadable" [])]
    _ -> plain ""
  places a n = join "; " [say "place" [R (ref "place_file" [i]), N l, W (kindName k)] | [i, l, k] <- slice "places" a n]
  cancelPlaces a n = join "; " [say "cancel_place" [R (ref "place_file" [i]), N l] | [i, l] <- slice "cancel_places" a n]
  sentence r = case r of
    [0, f, regions, a, n, _, _] ->
      say "duplicate" [file f, N regions, P (join "; " [say "match" [R (ref "match_file" [k]), N s, N e, N t] | [k, s, e, t] <- slice "matches" a n])]
    [1, f, ls, cap, fence, b, k] -> overBudget k f ls cap b (P (note fence))
    [2, f, ls, permille, soft, cap, _] -> say "graded_zone" [file f, N ls, N permille, N soft, N cap]
    [3, sites, budget, fence, a, n, _] -> join "" [say "tombstone_over" [N sites, N budget, P (places a n)], note fence]
    [4, f, novel, u, k, l, _] -> say "flow_novel" [N novel, file f, R (ref "unit" [u]), W (flowKind k), N l]
    [5, e, _, _, _, _, _] -> say "config_unreadable" [R (ref "error" [e])]
    [6, sites, k, a, n, _, _] -> say "tombstone_instructed" [N sites, P (say (instructedWord k) []), P (places a n)]
    _ -> plain ""
  cancelled r = case r of
    [k, sites, budget, fence, a, n] -> join "" [say ("cancel_" <> nameOf (map snd Cancel.kindNames) k) [N sites, N budget, P (cancelPlaces a n)], note fence]
    _ -> plain ""
  overBudget k f ls cap b n = case k of
    0 -> say "over_budget_cross" [file f, N b, N ls, N cap, n]
    1 -> say "over_budget_growth" [file f, N cap, N b, N ls, n]
    3 -> say "over_budget_new" [file f, N ls, N cap, n]
    _ -> say "over_budget" [file f, N ls, N cap, n]
  instructedWord k = case k of
    1 -> "instructed_remove"
    2 -> "instructed_avoid"
    _ -> "instructed_both"
  kindName = nameOf kindNames
  flowKind = nameOf Flow.kinds
