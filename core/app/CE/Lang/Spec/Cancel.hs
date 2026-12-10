{-# LANGUAGE DataKinds #-}
{-# LANGUAGE DerivingVia #-}

-- | The cancel table's shape (plan v2.36 steps 5 and 6): one language's
-- `[cancel]` table, with the measuring side's field names
-- (cli/src/cancel/spec.rs). What each row means is documented at the
-- data (CE.Lang.Cancel for kinds 0 and 4, CE.Lang.CancelShapes for
-- kinds 1-3).
module CE.Lang.Spec.Cancel (CancelSpec (..)) where

import CE.Lang.Table (Blank (..), Row (..))
import Data.Aeson
import GHC.Generics (Generic)

-- | Kind 0's inert strings (`[parent kind, node kind]`: a string
-- literal that is a whole statement), kind 4's stub statements
-- (`[class, node kind, operand, head]`) and its fixed signatures
-- (`[holder kind, position, word]`) and its constructors (`[unit kind,
-- position, word]`), and whether the grammar gives an empty unit no
-- body at all (`empty_body_absent`, plan v2.36 step 7); kinds 1-3's
-- shapes.
data CancelSpec = CancelSpec
  { caInertString :: [(String, String)]
  , caStubStatements :: [(String, String, String, String)]
  , caFixedSignature :: [(String, String, String)]
  , caConstructors :: [(String, String, String)]
  , caFalseLiterals :: [(String, String)]
  , caGroups :: [String]
  , caConjunctions :: [(String, String, String, String)]
  , caGuards :: [(String, String, String)]
  , caJumpBeforeRun :: Bool
  , caRedefinition :: Bool
  , caEmptyBodyAbsent :: Bool
  , caLists :: [String]
  , caDecorators :: [String]
  , caAdditive :: [(String, String, String, String, String)]
  , caNameLeaves :: [String]
  , caCallNodes :: [String]
  , caUnevaluated :: [String]
  , caCalls :: [(String, String, String, String, String, String)]
  , caAugmented :: [(String, String, String, String, String, String)]
  , caInverse :: [(String, String, String)]
  }
  deriving stock (Eq, Generic)
  deriving (Blank, FromJSON, ToJSON) via Row 2 CancelSpec
