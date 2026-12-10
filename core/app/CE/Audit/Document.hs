-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | The Stop audit's and the git-hook faces' sentences as a document
-- family (plan v2.32 step 5; design booklet
-- docs/reference/authority-track.md §6): no report document — its
-- `document` is `{}` — only what each face says and the one bit it
-- acts on. The Stop face (0) speaks only to block, its reasons joined
-- into the hook's `reason` (a gated submodule's prefixed with its
-- mount); the git-hook faces (1 precommit, 2 commitmsg) print the
-- tombstone summary, the tombstone reason when it blocks, then the
-- duplicate verdict or the staged summary, and refuse the commit on
-- either deny-tier verdict. The decisions the faces made from counts
-- are made here: the tombstone leg blocks under its deny tier, on the
-- core's `over`, over a whole measurement; the duplicate verdict
-- blocks under the guard's deny mode on its fail bit.
module CE.Audit.Document (doc) where

import qualified CE.Cancel as Cancel
import CE.Document.Contract
import CE.Document.Read (Say, spoken)
import CE.Text
import qualified CE.Text.Audit as T
import CE.Tombstone (kindNames)
import Data.Aeson (Value, object)
import Data.Foldable (asum)

doc :: DocFamily
doc = spoken T.catalogue lines' (const blocked) (docFamily "audit" "" statement checked (const (object [])) [])

-- | `face` 0 stop / 1 precommit / 2 commitmsg; `git` 1 when the change
-- was gathered; `unreadable` 1 when commitmsg could not read its
-- message (the `message` reference); `mounted` 1 for a gated
-- submodule's audit (the `mount` reference); `mode` the guard's tier
-- (0 observe, 1 warn, 2 ask, 3 deny); `changed` the staged files. `net`
-- the net lines (one row; it may be negative); `dups` the duplicate
-- verdict [blocks, fail] (no row: it degraded) with the shown `blocks`
-- [k, a start, a end, b start, b end, tokens]; `tomb` the tombstone leg
-- [state (1 judged, 2 degraded: `error` 0), sites, label, prose,
-- erased, budget, tier, over, unread pairs, bounded pairs] (no row: no
-- leg) with the shown `places` [i, line, kind]; `instructed` (plan
-- v2.36 step 3, optional) the sites only an instruction made [count,
-- kinds (1 remove, 2 avoid, 3 both; 0 with no site), overInstructed];
-- `cancel` (plan v2.36 step 5, optional: the class is off unless
-- declared) the cancel leg [state (1 judged, 2 degraded:
-- `cancel_error`), sites, then the site count of each kind in CE.Cancel's
-- kindNames order (commented, switched, overridden, inverse, shell),
-- budget, tier, over, unread pairs, bounded pairs] with the shown
-- `cancel_places` [i, line, kind], whose files ride the `places` range;
-- `cancel_tiers` (plan v2.36 step 7, optional) each kind's tier in
-- kindNames order (0 observe, 1 warn, 2 ask, 3 deny, 4 off) and the
-- core's tier-group conditions [overWarn, overDeny] (CE.Cancel) — with
-- it the leg blocks on overDeny and speaks the warn group's kinds;
-- `stop` (step 7, optional, the Stop face) the session's summary since
-- its previous Stop [writes probed, writes refused, duplicate blocks,
-- what that count is: 0 the blocks the change brought against HEAD, 1
-- every convicted block (the novelty count passed its work bound), 2
-- every convicted block (the novelty count could not be read)].
statement :: String
statement =
  "range blocks\nrange places\nrange errors\n\
  \fact face judged\nfact git judged\nfact unreadable judged\nfact mounted judged\n\
  \fact mode judged\nfact changed judged\n\
  \rows net 1 judged -\nrows dups 2 judged - -\nrows blocks 6 judged blocks - - - - -\n\
  \rows tomb 10 judged - - - - - - - - - -\nrows places 3 judged places - -\n\
  \rows instructed 3 judged - - -\noptional instructed\n\
  \rows cancel 12 judged - - - - - - - - - - - -\nrows cancel_places 3 judged places - -\n\
  \optional cancel cancel_places\nref cancel_error\n\
  \rows cancel_tiers 7 judged - - - - - - -\nrows stop 4 judged - - - -\noptional cancel_tiers stop\n\
  \ref block_a blocks\nref block_b blocks\nref place_file places\nref error errors\nref mount\nref message\n"

checked :: DocReq -> Maybe String
checked req =
  asum
    [ asum [single req t | t <- ["net", "dups", "tomb", "instructed", "cancel", "cancel_tiers", "stop"]]
    , if fact req "face" > 2 then Just "facts: face is not 0..2" else Nothing
    , bits req ["git", "unreadable", "mounted"]
    , if fact req "mode" > 3 then Just "facts: mode is not 0..3" else Nothing
    , codes req "dups" 1 0 1
    , codes req "tomb" 0 1 2
    , codes req "tomb" 6 0 3
    , codes req "tomb" 7 0 1
    , codes req "places" 2 0 (toInteger (length kindNames) - 1)
    , codes req "instructed" 1 0 3
    , codes req "instructed" 2 0 1
    , codes req "cancel" 0 1 2
    , codes req "cancel" 8 0 3
    , codes req "cancel" 9 0 1
    , asum [Just "cancel_places: not a cancel kind" | [_, _, k] <- rows req "cancel_places", k `notElem` map fst Cancel.kindNames]
    , asum [codes req "cancel_tiers" c 0 4 | c <- [0 .. 4]]
    , asum [codes req "cancel_tiers" c 0 1 | c <- [5, 6]]
    , codes req "stop" 3 0 2
    , case rows req "tomb" of
        [2 : _] | range req "errors" < 1 -> Just "tomb: degraded without an error"
        _ -> Nothing
    ]

-- | The tombstone leg's row and the duplicate verdict's, when present.
tomb, dups :: DocReq -> Maybe [Integer]
tomb req = case rows req "tomb" of [t] -> Just t; _ -> Nothing
dups req = case rows req "dups" of [d] -> Just d; _ -> Nothing

-- | The leg blocks: judged, deny tier, the core's `over`, a whole
-- measurement.
tombBlocks :: DocReq -> Bool
tombBlocks req = case tomb req of
  Just [1, _, _, _, _, _, 3, 1, unread, bounded] -> unread + bounded == 0
  _ -> False

-- | The cancel leg blocks as the tombstone leg does: judged, the
-- core's condition, a whole measurement. With `cancel_tiers` the
-- condition is the deny group's (overDeny); without it the leg's one
-- tier is deny and `over` holds.
cancelBlocks :: DocReq -> Bool
cancelBlocks req = cancelWhole req && case (rows req "cancel", cancelTiers req) of
  ([1 : _], Just (_, _, 1)) -> True
  ([[1, _, _, _, _, _, _, _, 3, 1, _, _]], Nothing) -> True
  _ -> False

-- | The warn group speaks (Stop face): judged, whole, overWarn.
cancelWarnsHeld :: DocReq -> Bool
cancelWarnsHeld req = cancelWhole req && case (rows req "cancel", cancelTiers req) of
  ([1 : _], Just (_, 1, _)) -> True
  _ -> False

-- | The cancel leg read every pair whole.
cancelWhole :: DocReq -> Bool
cancelWhole req = case rows req "cancel" of
  [[_, _, _, _, _, _, _, _, _, _, unread, bounded]] -> unread + bounded == 0
  _ -> False

-- | The optional `cancel_tiers` row: the kinds' tiers, overWarn, overDeny.
cancelTiers :: DocReq -> Maybe ([Integer], Integer, Integer)
cancelTiers req = case rows req "cancel_tiers" of
  [[t0, t1, t2, t3, t4, w, d]] -> Just ([t0, t1, t2, t3, t4], w, d)
  _ -> Nothing

-- | A kind's tier: its `cancel_tiers` column, or the leg's one tier.
kindTier :: DocReq -> Integer -> Integer
kindTier req k = case (cancelTiers req, rows req "cancel") of
  (Just (ts, _, _), _) -> sum (take 1 (drop (fromInteger k) ts))
  (Nothing, [r]) -> sum (take 1 (drop 8 r))
  _ -> 0

dupBlocks :: DocReq -> Bool
dupBlocks req = fact req "mode" == 3 && fmap (take 1 . drop 1) (dups req) == Just [1]

-- | The git-hook faces' warning: sites only an instruction made, past
-- the budget (`overInstructed`), under a tier that is not observe, over
-- a whole measurement -- said, never refused: warn at most until the
-- row's own record clears the gate (plan v2.36 step 7).
instructedWarns :: DocReq -> Bool
instructedWarns req = case (tomb req, rows req "instructed") of
  (Just [1, _, _, _, _, _, tier, _, unread, bounded], [[c, _, 1]]) -> c > 0 && tier /= 0 && unread + bounded == 0
  _ -> False

-- | The tombstone leg speaks at warn (the Stop face's voice): judged,
-- warn or ask tier, the core's `over`, a whole measurement.
tombWarns :: DocReq -> Bool
tombWarns req = case tomb req of
  Just [1, _, _, _, _, _, tier, 1, unread, bounded] -> tier `elem` [1, 2] && unread + bounded == 0
  _ -> False

-- | The duplicate verdict at a warn or ask mode (the Stop face's voice).
dupWarns :: DocReq -> Bool
dupWarns req = fact req "mode" `elem` [1, 2] && fmap (take 1 . drop 1) (dups req) == Just [1]

-- | The Stop blocks / the commit is refused.
blocked :: DocReq -> Bool
blocked req = fact req "git" == 1 && fact req "unreadable" == 0 && (tombBlocks req || cancelBlocks req || dupBlocks req)

lines' :: Say -> Value -> DocReq -> [Line]
lines' say _ req
  | fact req "unreadable" == 1 = [line 1 (say "unreadable" [R (ref "message" [])])]
  | fact req "git" /= 1 = [line 1 (say "not_git" [faceWord]) | face /= 0]
  | face == 0 = case reasons <> stopVoice of
      first : rest | flag req "mounted" -> map (line 0) (say "mount" [R (ref "mount" []), P first] : rest)
      rs -> map (line 0) rs
  | otherwise = map (line 0) (summary <> cancelSummary say req faceWord <> [instructedWarn | instructedWarns req] <> [tombReason | tombBlocks req] <> cancelReasons say req subject <> [duplicate])
 where
  face = fact req "face"
  faceWord = W (case face of 0 -> "audit"; 2 -> "commitmsg"; _ -> "precommit")
  net = case rows req "net" of [[n]] -> n; _ -> 0
  reasons = [dupReason | dupBlocks req] <> [tombReason | tombBlocks req] <> cancelReasons say req subject
  -- the Stop face's voice (plan v2.36 step 7): warn-tier verdicts, the
  -- instructed warning, the summary; riding the block reason when the
  -- Stop blocks, else the hook's systemMessage
  stopVoice =
    [dupReason | dupWarns req] <> [tombReason | tombWarns req] <> [instructedWarn | instructedWarns req]
      <> cancelWarns say req subject
      <> stopSummary say req
  dupReason = say "dup_reason" [P subject, N (maybe 0 (sum . take 1) (dups req)), W (signed net), P (join "; " (map block (rows req "blocks"))), P dupTail]
  dupTail = say (if face == 0 then "dup_tail_stop" else "dup_tail_git") []
  block r = case r of
    [k, sa, ae, bs, be, t] -> say "block" [R (ref "block_a" [k]), N sa, N ae, R (ref "block_b" [k]), N bs, N be, N t]
    _ -> plain ""
  shown = join "; " [say "place" [R (ref "place_file" [i]), N l, W (nameOf kindNames k)] | [i, l, k] <- rows req "places"]
  subject = say (case face of 1 -> "subject_precommit"; 2 -> "subject_commitmsg"; _ -> "subject_stop") []
  instructedWarn = case rows req "instructed" of
    [[c, k, _]] -> say "instructed" [faceWord, N c, P (say (instructedWord k) []), P shown]
    _ -> plain ""
  tombReason = case tomb req of
    Just (_ : sites : _ : _ : _ : budget : _) -> say "tomb_reason" [P subject, N sites, N budget, P shown]
    _ -> plain ""
  summary = case tomb req of
    Just (2 : _) -> [say "tomb_degraded" [faceWord, R (ref "error" [0])]]
    Just [1, sites, label, prose, erased, _, tier, _, unread, bounded]
      | sites > 0 ->
          [ join "" $
              say "sites" [faceWord, N sites, N label, N prose, N erased, P shown, W (tierWord tier)]
                : [say "incomplete" [P (say "unread" [N unread, N bounded])] | unread + bounded > 0]
          ]
    _ -> []
  duplicate = case dups req of
    Nothing -> say "staged_degraded" [faceWord, N (fact req "changed"), W (signed net)]
    Just (0 : _) -> say "staged" [faceWord, N (fact req "changed"), W (signed net)]
    Just _ -> dupReason

-- | The instructed sentence's word for the instruction kinds (1
-- remove, 2 avoid, 3 both).
instructedWord :: Integer -> String
instructedWord k = case k of
  1 -> "instructed_remove"
  2 -> "instructed_avoid"
  _ -> "instructed_both"

-- | A tier code's word (0 observe, 1 warn, 2 ask, 3 deny).
tierWord :: Integer -> String
tierWord = nameOf (words "observe warn ask deny")

-- | The cancel leg's shown sites of the kinds `ks`, `file:line` each.
cancelShown :: Say -> DocReq -> [Integer] -> Piece
cancelShown say req ks = join "; " [say "cancel_place" [R (ref "place_file" [i]), N l] | [i, l, k] <- rows req "cancel_places", k `elem` ks]

-- | The cancel leg's reasons when it blocks, one per deny kind with
-- sites, each under the face's `subject`.
cancelReasons :: Say -> DocReq -> Piece -> [Piece]
cancelReasons say req subject = [p | cancelBlocks req, p <- cancelKinds say req subject (== 3)]

-- | The warn group's sentences (the Stop face's voice): every kind at
-- warn or above with sites, less those already a block reason.
cancelWarns :: Say -> DocReq -> Piece -> [Piece]
cancelWarns say req subject = [p | cancelWarnsHeld req, p <- cancelKinds say req subject spoken']
 where
  spoken' t = t `elem` [1, 2] || (t == 3 && not (cancelBlocks req))

-- | One reason per kind with sites whose tier `pick` keeps.
cancelKinds :: Say -> DocReq -> Piece -> (Integer -> Bool) -> [Piece]
cancelKinds say req subject pick = case rows req "cancel" of
  [_ : _ : rest]
    | (counts, budget : _) <- splitAt 5 rest ->
        [ say ("cancel_reason_" <> name) [P subject, N n, N budget, P (cancelShown say req [k])]
        | ((k, name), n) <- zip Cancel.kindNames counts
        , n > 0
        , pick (kindTier req k)
        ]
  _ -> []

-- | The Stop face's summary (plan v2.36 step 7): writes probed and
-- refused since the session's previous Stop, the duplicate blocks named
-- by what the count is (`dupState`), the tombstone and cancel sites at
-- this Stop — silent when all are zero.
stopSummary :: Say -> DocReq -> [Piece]
stopSummary say req = case rows req "stop" of
  [[probed, refused, dupBlocks', dupState]] | any (> 0) counts -> [say "stop_summary" fills]
   where
    counts = [probed, refused, dupBlocks', sitesOf "tomb", sitesOf "cancel"]
    dup = say (nameOf (words "dup_new dup_bound dup_unread") dupState) [N dupBlocks']
    fills = [N probed, N refused, P dup, N (sitesOf "tomb"), N (sitesOf "cancel")]
  _ -> []
 where
  sitesOf t = case rows req t of
    [1 : sites : _] -> sites
    _ -> 0

-- | The git-hook faces' cancel summary: the degraded line, or the sites
-- with the incomplete note when the measurement was not whole.
cancelSummary :: Say -> DocReq -> Fill -> [Piece]
cancelSummary say req faceWord = case rows req "cancel" of
  [2 : _] -> [say "cancel_degraded" [faceWord, R (ref "cancel_error" [])]]
  [[1, sites, c0, c1, c2, c3, c4, _, tier, _, unread, bounded]]
    | sites > 0 ->
        [ join "" $
            say "cancel_sites" (faceWord : map N [sites, c0, c1, c2, c3, c4] <> [P (cancelShown say req (map fst Cancel.kindNames)), W (tierWord tier)])
              : [say "incomplete" [P (say "unread" [N unread, N bounded])] | unread + bounded > 0]
        ]
  _ -> []
