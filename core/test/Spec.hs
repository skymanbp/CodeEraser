-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | Base-only deterministic checks for the ce-core wire layer.
-- The golden fixtures under contracts/fixtures/ are shared with the
-- Rust side (cli/tests/it/core_wire.rs): byte drift on either side
-- reddens both suites.
module Main (main) where

import qualified AdvisoryProps
import qualified ArchProps
import qualified AuditProps
import qualified CandidatesProps
import qualified RankProps
import qualified RelocateProps
import qualified CoverProps
import qualified BagsProps
import qualified DocPairsProps
import qualified MovesProps
import qualified DeclProps
import qualified DocumentProps
import qualified DocumentProps4
import qualified DocumentProps5
import qualified DocumentProps6
import qualified StructureEquivProps
import qualified VerdictEquivProps
import qualified TrendEquivProps
import qualified EraseEquivProps
import qualified SimilarEquivProps
import qualified TombstoneEquivProps
import qualified TombstoneProps
import qualified CancelProps
import qualified SimilarProps
import qualified ClassProps
import qualified CloneProps
import qualified EntropyProps
import qualified EraseProps
import qualified FlowProps
import qualified FlowLiveProps
import qualified GraphWireProps
import qualified GraphProps
import qualified GraphPointProps
import qualified GraphRootsProps
import qualified JoinProps
import qualified LangProps
import qualified MergeProps
import qualified MergeReferenceProps
import qualified PackProps
import qualified QueryProps
import qualified Reference
import qualified ReferenceGraph
import qualified ReferenceJaccard
import qualified ReferenceHs
import qualified ReferenceRs
import qualified ReferenceHtml
import qualified ReferenceMd
import qualified ReferenceTs
import qualified ReferenceJava
import qualified QueryReferenceProps
import qualified ReferenceResolve
import qualified ResolveProps
import qualified ResolvePyAlsoProps
import qualified ResolveHolderProps
import qualified ScanCyclesProps
import qualified ScanEventsProps
import qualified ScanReferenceProps
import qualified ScanProps
import qualified SpellProps
import qualified StructureModularityProps
import qualified StructureProps
import qualified TrendProps
import qualified VerdictProps
import qualified SpecProbes
import qualified SplitProps
import qualified SplitZoneProps
import qualified StackingProps
import qualified FourClassReferenceProps
import qualified VerdictKnobProps
import qualified VerdictLeverProps
import qualified VerdictWireProps
import qualified VerdictFenceProps
import qualified SoftProps
import qualified TextProps
import qualified CE.Protocol as Protocol
import Control.Monad (unless)
import qualified Data.ByteString.Char8 as B8
import System.Exit (exitFailure)
import System.IO (hSetEncoding, stderr, stdout, utf8)
import WireHarness (coreVersion, runChecks)

-- | cabal test runs with the package root (core/) as cwd.
fixtureDir :: FilePath
fixtureDir = "../contracts/fixtures/"

main :: IO ()
main = do
  -- Test names carry Unicode (≥, −); GHC's String output encodes
  -- with the host locale, so a non-UTF-8 Windows codepage crashes
  -- the whole suite mid-run. The harness pins its own encoding.
  hSetEncoding stdout utf8
  hSetEncoding stderr utf8
  results <- sequence batteries
  unless (and results) exitFailure

-- | The golden pair files, in the order the suite runs them (the tests
-- subrepo's fixture_contract reads these lines as its list).
goldens :: [IO Bool]
goldens =
  [ goldenPairs "handshake/hello-ok.ndjson"
  , goldenPairs "handshake/wire-errors.ndjson"
  , goldenPairs "fourclass/golden.ndjson"
  , goldenPairs "graph/golden.ndjson"
  , goldenPairs "clone/golden.ndjson"
  , goldenPairs "docdup/golden.ndjson"
  , goldenPairs "verdict/golden.ndjson"
  , goldenPairs "scan/golden.ndjson"
  , goldenPairs "structure/golden.ndjson"
  , goldenPairs "trend/golden.ndjson"
  , goldenPairs "erase/golden.ndjson"
  , goldenPairs "audit/golden.ndjson"
  , goldenPairs "tombstone/golden.ndjson"
  , goldenPairs "similar/golden.ndjson"
  , goldenPairs "query/golden.ndjson"
  , goldenPairs "flow/golden.ndjson"
  , goldenPairs "merge/golden.ndjson"
  , goldenPairs "arch/golden.ndjson"
  , goldenPairs "tables/golden.ndjson"
  , goldenPairs "document/golden.ndjson"
  , goldenPairs "resolve/golden.ndjson"
  , goldenPairs "candidates/golden.ndjson"
  , goldenPairs "rank/golden.ndjson"
  , goldenPairs "docpairs/golden.ndjson"
  , goldenPairs "moves/golden.ndjson"
  , goldenPairs "bags/golden.ndjson"
  , goldenPairs "relocate/golden.ndjson"
  , goldenPairs "cover/golden.ndjson"
  , goldenPairs "cancel/golden.ndjson"
  ]

-- | Every battery: the goldens, the judgments, and what they are settled
-- against — the verdict and the four-class judgment, each family against
-- its second implementation, the definition package, the documents, the
-- resolver and the report strings.
batteries :: [IO Bool]
batteries = goldens <> judgments <> settled
 where
  settled =
    -- the verdict, its soft line, text and split, and the four-class judgment
    [ VerdictProps.battery
    , VerdictWireProps.battery
    , VerdictFenceProps.battery
    , VerdictKnobProps.battery
    , VerdictLeverProps.battery
    , SoftProps.battery
    , TextProps.battery
    , SplitProps.battery
    , SplitZoneProps.battery
    , ClassProps.battery
    , StackingProps.battery
    , FourClassReferenceProps.battery
    , DeclProps.battery
    -- each judgment family against its second implementation
    , TombstoneEquivProps.battery
    , SimilarEquivProps.battery
    , EraseEquivProps.battery
    , TrendEquivProps.battery
    , VerdictEquivProps.battery
    , StructureEquivProps.battery
    -- the definition package, the documents, the resolver and the report strings
    , LangProps.battery
    , DocumentProps.battery
    , DocumentProps4.battery
    , DocumentProps5.battery
    , DocumentProps6.battery
    , ResolveProps.battery
    , ResolvePyAlsoProps.battery
    , ResolveHolderProps.battery
    , SpellProps.battery
    ]

-- | The judgments: the structural probes, each judgment against a second
-- spelling of it, and every family's battery.
judgments :: [IO Bool]
judgments =
  -- the structural probes and the reference evaluators
  [ SpecProbes.structural
  , SpecProbes.refusalProbes
  , SpecProbes.docdupStructural
  , SpecProbes.costModel
  , Reference.equivalence
  , QueryReferenceProps.equivalence
  , ReferenceResolve.equivalence
  , ReferenceJava.equivalence
  , ReferenceHs.equivalence
  , ReferenceTs.equivalence
  , ReferenceRs.equivalence
  , ReferenceMd.equivalence
  , ReferenceHtml.equivalence
  , ReferenceGraph.equivalence
  , ReferenceJaccard.equivalence
  -- the families' batteries, graph to arch
  , GraphProps.battery
  , GraphRootsProps.battery
  , GraphPointProps.battery
  , GraphWireProps.battery
  , AdvisoryProps.battery
  , CloneProps.battery
  , CandidatesProps.battery
  , RankProps.battery
  , BagsProps.battery
  , DocPairsProps.battery
  , MovesProps.battery
  , EntropyProps.battery
  , JoinProps.battery
  , ScanProps.battery
  , ScanCyclesProps.battery
  , ScanEventsProps.battery
  , ScanReferenceProps.battery
  , StructureProps.battery
  , StructureModularityProps.battery
  , TrendProps.battery
  , EraseProps.battery
  , AuditProps.battery
  , TombstoneProps.battery
  , CancelProps.battery
  , RelocateProps.battery
  , CoverProps.battery
  , SimilarProps.battery
  , QueryProps.battery
  , PackProps.battery
  , FlowProps.battery
  , FlowLiveProps.battery
  , MergeProps.battery
  , MergeReferenceProps.battery
  , ArchProps.battery
  ]

-- | One named check through the shared runner.
check :: String -> Bool -> IO Bool
check name ok = runChecks [(name, ok)]

-- | Fixture files alternate request line / expected reply line.
-- Trailing \r is stripped defensively: .gitattributes pins *.ndjson
-- to -text, but a stray CRLF checkout must not turn a byte-golden
-- mismatch into a mystery.
goldenPairs :: FilePath -> IO Bool
goldenPairs file = do
  raw <- B8.readFile (fixtureDir <> file)
  let rows = pairs (filter (not . B8.null) (map stripCR (B8.lines raw)))
  results <- mapM (checkPair file) (zip [1 :: Int ..] rows)
  pure (and results)
 where
  stripCR l = if not (B8.null l) && B8.last l == '\r' then B8.init l else l
  pairs (a : b : rest) = (a, b) : pairs rest
  pairs [] = []
  pairs [_] = error (file <> ": odd line count — fixtures are request/reply pairs")

checkPair :: FilePath -> (Int, (B8.ByteString, B8.ByteString)) -> IO Bool
checkPair file (n, (request, expected)) = do
  let got = Protocol.respond coreVersion request
  ok <- check (file <> " pair " <> show n) (got == expected)
  unless ok $ do
    B8.putStrLn ("  expected: " <> expected)
    B8.putStrLn ("  got:      " <> got)
  pure ok
