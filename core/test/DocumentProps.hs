-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | The document family's battery for step 3's five families (plan
-- v2.32 step 3; design booklet docs/reference/authority-track.md §5;
-- step 4's seven are DocumentProps4's): each family's empty document
-- is the catalogue's and has the fields its statement table below
-- names; over two hundred seeded requests per family every reference
-- names a stated class inside its ranges, every count is its rows'
-- measure, what sorts by a path sorts by its rank, and the same
-- request assembles to the same bytes; the contract refuses by name;
-- past the cap the empty document is answered with its reason; the
-- package carries the catalogue and its digest moves with it.
module DocumentProps (battery) where

import CE.Cancel.Factory (factory)
import CE.Document (catalogue, emptyOf, families, respond)
import CE.Document.Contract (DocFamily (..), docRowCap, nameOf)
import CE.Lang (digestOf, pack)
import qualified CE.Resolve.Tables as ResolveTables
import CE.Limits (limits)
import CE.Tables (package, tablesDigest)
import CE.Tombstone (kindNames)
import Data.Aeson
import qualified Data.Aeson.Key as Key
import qualified Data.Aeson.KeyMap as KM
import qualified Data.ByteString.Lazy as BL
import Data.Foldable (toList)
import Data.List (zip4)
import Data.Maybe (fromMaybe)
import qualified Data.Set as S
import DocumentGen (docRequest, requests)
import DocumentHarness (at, documentOf, emptiesHeld, emptyRequest, familiesNamed, fieldsHeld, int, ints, items, judgedBy, path, rankOf, refsHeld, refsIn, sameBytes)
import WireHarness (field, refusedBy, replyObjWith, runLegs, setKey)

battery :: IO Bool
battery =
  runLegs
    [ "every family's empty document is the catalogue's"
    , "every empty document has the fields its statement names"
    , "every reference in 200 documents per family is a stated class inside its ranges"
    , "every count in 200 documents per family is its rows' measure"
    , "folded references and listed findings sort by their path's rank"
    , "the same request assembles to the same bytes"
    , "the contract refuses by name"
    , "past the row cap the empty document, its reason named"
    , "the package carries the catalogue and the digest moves with it"
    , "the seeded documents are not vacuous: every road and every sorted list occurs"
    , "the limits package holds its stated keys, group by group"
    , "a query's goals name their answers, an answer its proof rows below the root, a row its depth"
    , "an assertion's proof root labels its arguments by the goal's sorts"
    , "a name by code is empty off the table, below it and past it"
    ]
    [emptiesHeld five, fieldsHeld fieldTable five, referencesHeld, countsMeasured, ranked, sameBytes (take 50 judged), refusals, capped, catalogued, seeded, limitsHeld, groupedByWalk, assertRoot, namesGuarded]
 where
  namesGuarded = map (nameOf ["a", "b"]) [-1, 0, 1, 2, 2 ^ (63 :: Int), 2 ^ (64 :: Int)] == ["", "a", "b", "", "", ""]

-- | Step 3's families.
five :: [DocFamily]
five = familiesNamed (words "arch query rules flow merge")

-- | Each family's fields, `family key type` (a `ref` is the reason, a
-- reference to the measuring side's text): today's report shape.
fieldTable :: String
fieldTable =
  "arch schema string\narch counts object\narch layers array\narch cuts array\narch clusters array\n\
  \arch misplaced array\narch impact array\narch metrics array\narch degraded ref\n\
  \query schema string\nquery program object\nquery goals array\nquery answers array\nquery proof array\n\
  \query errors array\nquery counts object\nquery degraded ref\n\
  \rules schema string\nrules program object\nrules goals array\nrules answers array\nrules proof array\n\
  \rules errors array\nrules counts object\nrules degraded ref\n\
  \flow schema string\nflow counts object\nflow findings array\nflow refused array\nflow degraded ref\n\
  \merge schema string\nmerge counts object\nmerge unsendable object\nmerge groups array\nmerge degraded ref\n"

-- | Every request with its document, per family.
judged :: [(DocFamily, Value, Value)]
judged = judgedBy requests five

referencesHeld :: Bool
referencesHeld = length judged == 1000 && refsHeld judged

countsMeasured :: Bool
countsMeasured = all measured judged
 where
  count d k = int (path ["counts", k] d)
  size r t = toInteger (length (ints (path ["rows", t] r)))
  factOf r k = int (path ["facts", k] r)
  measured (f, r, d) = case dfName f of
    "arch" ->
      and [count d t == size r t | t <- words "files dirs edges pkgEdges focus cuts misplaced impact"]
        && count d "clusters" == toInteger (S.size (S.fromList [c | [_, c] <- ints (path ["rows", "clusters"] r)]))
    "flow" ->
      count d "findings" == size r "findings"
        && count d "refused" == size r "unlowered" + size r "refused"
        && count d "shown" == toInteger (maybe 0 length (path ["findings"] d >>= asArray))
        && and [count d k == factOf r k | k <- words "units stmts vars uses dynamicUnits"]
        && count d "judged" == toInteger (length (filter (judgedFinding r) (ints (path ["rows", "findings"] r))))
    "merge" ->
      and [count d k == size r k | k <- words "groups members holes"]
        && count d "suggestions" == size r "groups"
        && count d "feasible" == toInteger (length [() | g <- ints (path ["rows", "groups"] r), take 1 (drop 4 g) == [1]])
        && and [count d k == factOf r k | k <- words "nodes merged_duplicates"]
        && and [int (path ["unsendable", k] d) == factOf r k | k <- words "not_isomorphic no_slot_table unbuilt over_cap"]
    _ -> and [count d k == factOf r k | k <- words "rules queries asserts strata facts derived answers violations proofNodes proofTruncated"]
  asArray v = case v of Array xs -> Just (toList xs); _ -> Nothing
  judgedFinding r row = case row of
    [file, _, k, _, _, _] -> k /= 3 && maybe False (`elem` flowJudged) (lookup file [(g, l) | [g, l] <- ints (path ["rows", "langs"] r)])
    _ -> False
  flowJudged = fromMaybe [] (path ["flow", "judged"] catalogue >>= asInts)
  asInts v = case fromJSON v of Success xs -> Just (xs :: [Integer]); _ -> Nothing

-- | A path reference's rank: a file's off `rankFiles`, a slashed
-- directory's off `rankDirs`.
placeOf :: Value -> Value -> Integer
placeOf r ref = case refsIn ref of
  [("slashed", _)] -> rankOf "rankDirs" r ref
  _ -> rankOf "rankFiles" r ref

ranked :: Bool
ranked = all sorted judged
 where
  sorted (f, r, d) = case dfName f of
    "arch" -> all (\c -> ascending (map (pairOf r) (list c "files"))) (list d "cuts")
    "flow" -> ascending (map (\x -> placeOf r (orNull (at x "path"))) (list d "findings")) && ascending (map (\x -> placeOf r (orNull (at x "path"))) (list d "refused"))
    _ -> True
  pairOf r x = (placeOf r (orNull (at x "from")), placeOf r (orNull (at x "to")))
  list = items
  orNull = fromMaybe Null
  ascending xs = and (zipWith (<=) xs (drop 1 xs))

-- | Each family's documents reach what the legs above read: folded
-- cuts with two references or more, two findings in one listing, all
-- three query roads and a degraded one, holes in a merge group.
seeded :: Bool
seeded = all (\(fam, test) -> any (\(f, _, d) -> dfName f == fam && test d) judged) cases
 where
  len v k = case at v k of Just (Array xs) -> length xs; _ -> 0
  cases =
    [ ("arch", \d -> any (\c -> len c "files" >= 2) (items d "cuts"))
    , ("flow", \d -> len d "findings" >= 2 && len d "refused" >= 2)
    , ("flow", \d -> at d "degraded" /= Just Null)
    , ("query", \d -> len d "goals" >= 1 && len d "proof" >= 1)
    , ("rules", \d -> any (\e -> at e "code" == Just (Number 0)) (items d "errors"))
    , ("rules", \d -> any (\e -> at e "code" /= Just (Number 0)) (items d "errors"))
    , ("query", \d -> at d "degraded" /= Just Null)
    , ("merge", \d -> any (\g -> len g "holes" >= 2) (items d "groups"))
    ]

-- | Each refusal: the request, edited, and the message it must name.
refusals :: Bool
refusals = and (zipWith (refusedBy respond) cases wanted)
 where
  arch = head'' (requests "arch")
  merge = head'' (requests "merge")
  flow = head'' (requests "flow")
  query = setKey "degraded" Null (head'' (map emptyRequest (familiesNamed ["query"])))
  rowsSet t v r = setKey "rows" (setKey t v (orNull (at r "rows"))) r
  orNull = fromMaybe Null
  head'' = foldr const Null
  cases =
    [ setKey "family" "nope" arch
    , dropKey "ranges" arch
    , setKey "ranges" (object ["files" .= int (path ["ranges", "files"] arch), "dirs" .= int (path ["ranges", "dirs"] arch)]) arch
    , rowsSet "bogus" (toJSON [[0 :: Int]]) arch
    , rowsSet "layers" (toJSON [[0 :: Int]]) arch
    , rowsSet "misplaced" (toJSON [[99 :: Int, 0]]) arch
    , setKey "degraded" (toJSON (5 :: Int)) arch
    , setKey "degraded" (toJSON (0 :: Int)) arch
    , setKey "degraded" (toJSON (0 :: Int)) (rowsSet "groups" (toJSON ([] :: [Value])) (rowsSet "members" (toJSON ([] :: [Value])) (rowsSet "holes" (toJSON ([] :: [Value])) (setKey "ranges" (object ["members" .= (0 :: Int), "why" .= (1 :: Int)]) (setKey "facts" (object ["nodes" .= (1 :: Int), "merged_duplicates" .= (0 :: Int), "not_isomorphic" .= (0 :: Int), "no_slot_table" .= (0 :: Int), "unbuilt" .= (0 :: Int), "over_cap" .= (0 :: Int), "only" .= (0 :: Int)]) merge)))))
    , rowsSet "layers" (toJSON ([] :: [Value])) arch
    , rowsSet "shown" (toJSON [[0 :: Int], [-1]]) flow
    , rowsSet "widths" (toJSON [[d, 2 ^ (64 :: Int), 1] | d <- [0 .. int (path ["ranges", "dirs"] arch) - 1]]) arch
    , rowsSet "preds" (toJSON [[2 ^ (64 :: Int) :: Integer]]) query
    , docRequest "guard" [("files", 1), ("matches", 2 ^ (65 :: Int)), ("places", 0), ("units", 0), ("errors", 0)] [("say", [[0, 0, 1, 2 ^ (64 :: Int), 0, 0, 0]]), ("matches", []), ("places", [])] [] Nothing
    ]
  wanted =
    [ "document: unknown family nope"
    , "document: missing ranges"
    , "ranges: missing why"
    , "rows: unknown key bogus"
    , "layers 0: malformed row (need 2 columns)"
    , "misplaced 0: column 0 out of range files"
    , "degraded: out of range why"
    , "degraded: with rows files"
    , "degraded: with fact nodes"
    , "layers: not one row per slot in order"
    , "shown 1: unknown kind; the catalogue lists unreachable, dead_store, unused_local, unused_param"
    , "widths 0: column 1 outside 0..9223372036854775807"
    , "preds 0: column 0 outside 0..9223372036854775807"
    , "say 0: out of range matches"
    ]
  dropKey k r = case r of
    Object o -> Object (KM.delete (Key.fromString k) o)
    v -> v

capped :: Bool
capped = case replyObjWith respond request of
  Just o ->
    field o "degraded" == Just (Bool True)
      && field o "reason" == Just "document_too_large"
      && fmap Just (field o "document") == Just (fmap emptyOf flow)
      && field o "counts" == Just (object ["rows" .= (docRowCap + 1)])
  Nothing -> False
 where
  flow = lookup "flow" [(dfName f, f) | f <- families]
  request =
    docRequest
      "flow"
      [("files", 0), ("why", 1)]
      [("shown", replicate (fromInteger docRowCap + 1) [0])]
      [(k, 0) | k <- words "units stmts vars uses dynamicUnits"]
      Nothing

catalogued :: Bool
catalogued =
  at package "document" == Just catalogue
    && at package "resolve" == Just ResolveTables.table
    && (at package "limits", at package "factory") == (Just limits, Just factory)
    && path ["tombstone", "kind_names"] package == Just (toJSON kindNames)
    && dropDocument package == pack
    && tablesDigest == digestOf package
    && tablesDigest /= digestOf pack
    && all (\f -> path [dfName f, "schema"] catalogue == Just (toJSON (dfSchema f))) (filter (not . null . dfSchema) families)
    && path ["flow", "kinds"] catalogue == Just (toJSON flowKindRows)
    && path ["flow", "judged"] catalogue == Just (toJSON flowJudgedRows)
    && BL.length (encode catalogue) > 0
 where
  -- name, advisory, and the two display labels (plan v2.32 step 5, R8),
  -- column by column: the core's table is row by row
  flowKindRows :: [(String, Bool, String, String)]
  flowKindRows =
    zip4
      (words "unreachable dead_store unused_local unused_param")
      [False, False, False, True]
      ["unreachable", "dead store", "unused local", "unused parameter"]
      (words "不可达 死存储 未用局部量 未用形参")
  flowJudgedRows = [code | Just (Array rs) <- [path ["languages", "rows"] pack], Object row <- toList rs, KM.lookup "flow_judged" row == Just (Bool True), Just (Number code) <- [KM.lookup "code" row]]
  -- the package is the definition pack plus the three tables the core
  -- adds: the document catalogue, the resolve config names (9.0.0) and
  -- the measuring side's limits (plan v2.33 W3)
  -- the package less what CE.Tables adds to the language pack: the
  -- three keys and the tombstone table's kind names
  dropDocument v = case v of
    Object o -> Object (KM.mapWithKey dropKinds (foldr KM.delete o ["factory", "limits", "resolve", "document"]))
    _ -> v
  dropKinds "tombstone" (Object t) = Object (KM.delete "kind_names" t)
  dropKinds _ t = t

-- | Every limits group with its key count (C32): a key dropped or added
-- on either side is a named failure, not a silently shorter object.
-- One key is a list, not a group: `score_opt_in`, the axes weighing 0
-- until named (the dead-file amendment, v2.35) - the dead axis alone.
limitsHeld :: Bool
limitsHeld = case limits of
  Object o ->
    [(Key.toString k, length g) | (k, Object g) <- KM.toAscList o] == stated
      && KM.size o == length stated + 1
      && KM.lookup "score_opt_in" o == Just (toJSON [4 :: Integer])
  _ -> False
 where
  stated = [("candidates", 4), ("caps", 13), ("clone", 6), ("dedup", 2), ("docdup", 5), ("graph", 2), ("moves", 2), ("score_defaults", 15), ("similar", 13), ("trend_defaults", 2), ("zone", 2)]

-- | An assertion's root row (1.9.2 W1): its head no rule defines, so
-- `preds` never lists it and the root once read sort −1, raw ids; it
-- reads the goal's sorts, as a query's root does — two nodes here.
assertRoot :: Bool
assertRoot = (documentOf r >>= \d -> headOf (items d "proof") >>= path ["args"]) == Just (toJSON [node 5, node 7])
 where
  r = setKey "rows" (object (["heads" .= [[0, 1, 2 :: Integer]], "goals" .= [[0, 1, 0, 0 :: Integer]], "answers" .= [[0, 5, 7 :: Integer]], "proof" .= [[0, 0, 0, -1, 9, 1006, 5, 7 :: Integer]]] <> [k .= ([] :: [[Integer]]) | k <- ["faults", "preds", "errors"]])) rules
  rules = case familiesNamed ["rules"] of f : _ -> setKey "degraded" Null (emptyRequest f); [] -> Null
  node v = object ["$" .= [String "value", toJSON (0 :: Integer), toJSON (v :: Integer)]]
  headOf xs = case xs of x : _ -> Just x; [] -> Nothing

-- | The query documents' grouping, restated as the walk the GUI once
-- did: a goal's answers are the rows naming it, an answer's proof the
-- rows of its goal and place with a parent, a row's depth the parent
-- links followed to the root; and some row sits two below its root.
groupedByWalk :: Bool
groupedByWalk = all held queries && any (any ((== Just (toJSON (2 :: Int))) . (`at` "depth")) . (`items` "proof")) queries
 where
  queries = [d | (f, _, d) <- judged, dfName f `elem` ["query", "rules"], not (null (items d "proof"))]
  held d = and [at g "answers" == Just (toJSON (answersOf d (at g "goal"))) | g <- items d "goals"] && and (zipWith (answerHeld d) [0 ..] (items d "answers")) && and [at p "depth" == Just (toJSON (depthOf d p)) | p <- items d "proof"]
  answersOf d g = [i | (i, a) <- zip [0 :: Int ..] (items d "answers"), at a "goal" == g]
  answerHeld d i a = at a "proof" == Just (toJSON [j | (j, p) <- zip [0 :: Int ..] (items d "proof"), at p "goal" == at a "goal", at p "answer" == Just (toJSON (place d i a)), int (at p "parent") >= 0])
  place d i a = length [() | b <- take i (items d "answers"), at b "goal" == at a "goal"]
  depthOf d p = length (takeWhile (/= Nothing) (take (length (items d "proof")) (drop 1 (iterate (>>= up d p) (Just p)))))
  up d p q = case [r | r <- items d "proof", at r "goal" == at p "goal", at r "answer" == at p "answer", at r "node" == at q "parent"] of
    r : _ -> Just r
    [] -> Nothing
