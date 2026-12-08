{-# LANGUAGE DataKinds #-}
{-# LANGUAGE DerivingVia #-}

-- | The cancel table's shape (plan v2.36 step 5): one language's
-- `[cancel]` table, with the measuring side's field names
-- (cli/src/cancel/spec.rs). What each row means is documented at the
-- data (CE.Lang.Cancel).
module CE.Lang.Spec.Cancel (CancelSpec (..)) where

import CE.Lang.Table (Blank (..), Row (..))
import Data.Aeson
import GHC.Generics (Generic)

-- | Kind 0's inert strings (`[parent kind, node kind]`: a string
-- literal that is a whole statement), kind 4's stub statements
-- (`[class, node kind, operand, head]`) and its fixed signatures
-- (`[holder kind, position, word]`).
data CancelSpec = CancelSpec
  { caInertString :: [(String, String)]
  , caStubStatements :: [(String, String, String, String)]
  , caFixedSignature :: [(String, String, String)]
  }
  deriving stock (Eq, Generic)
  deriving (Blank, FromJSON, ToJSON) via Row 2 CancelSpec
