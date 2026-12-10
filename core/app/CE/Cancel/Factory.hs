-- aeson 2.x object keys are Key, not String; string literals for
-- (.:)/(.=) need OverloadedStrings (Key's IsString instance).
{-# LANGUAGE OverloadedStrings #-}

-- | The residue classes' factory values (plan v2.36 step 7, pieces 2
-- and 3; design booklet docs/reference/residue-track.md §7): the tier
-- and budget each class, and each cancel kind, judges at when a
-- project declares nothing. One row per class or kind, read by the
-- measuring side off the definition package (`factory`, CE.Tables) —
-- no second copy there. The criterion, fixed before the readings
-- (docs/FPR-RESIDUE.md): a row ships `deny` iff its own record holds
-- at least one true site, at least 400 events, and events with a
-- strict-false site are at most 1 % of them; a row with no true site,
-- or with no independent reading under its final definition, ships
-- `off` (the tombstone class has no off: it measures at `observe` at
-- least). The gate it_residue_factory_gate recomputes every row from
-- the frozen records and compares it with this table.
module CE.Cancel.Factory (
  factory,
  tombstoneTier,
  instructedCap,
  cancelTiers,
  factoryBudget,
  tierCode,
) where

import CE.Cancel (kindNames)
import CE.Cancel.Cost
import Data.Aeson (Value, object, (.=))

-- | The tombstone class (the existing rule): strict 4 of 852 events on
-- the self repository, 0 of 400 on requests, write-time 0.23 % strict
-- on the local records — the owner's ruling of 2026-12-06.
tombstoneTier :: String
tombstoneTier = "deny"

-- | A tombstone site only an instruction made speaks at this tier at
-- most: its record holds no event (plan v2.36 step 4), so no reading
-- carries a promotion.
instructedCap :: String
instructedCap = "warn"

-- | Each cancel kind's factory tier, by kind code: kind 0 73 of 73
-- true over 8,647 events, kind 2 1 of 1 over 4,000 — both deny; kinds
-- 1 and 3 hold no site in their records, kind 4 no independent reading
-- under its final definition — off.
cancelTiers :: [(Integer, String)]
cancelTiers =
  [ (kindCommented, "deny")
  , (kindSwitched, "off")
  , (kindOverridden, "deny")
  , (kindInverse, "off")
  , (kindShell, "off")
  ]

-- | Both classes' factory budget: no site passes once the class speaks.
factoryBudget :: Integer
factoryBudget = 0

-- | A tier's code on the wire (knob values, document rows): the guard's
-- four in their order; `off` never crosses — an off kind is not
-- measured.
tierCode :: String -> Maybe Integer
tierCode t = lookup t (zip (words "observe warn ask deny") [0 ..])

-- | The package's `factory` key. `cancel.kinds` lists every judged
-- kind in code order as `[name, tier]`: the names are CE.Cancel's
-- `kindNames` (the measuring side's only copy of them), the tier the
-- kind's row above.
factory :: Value
factory =
  object
    [ "tombstone" .= object ["tier" .= tombstoneTier, "budget" .= factoryBudget, "instructed_cap" .= instructedCap]
    , "cancel"
        .= object
          [ "budget" .= factoryBudget
          , "kinds" .= [[name, maybe "off" id (lookup code cancelTiers)] | (code, name) <- kindNames]
          ]
    ]
