//! Which kinds a measurement reads (plan v2.36 step 7): a hook leg
//! measures only the kinds that are on — each kind at its factory tier
//! (the core's table, CE.Cancel.Factory) unless `[cancel]` says
//! otherwise — so a kind that is off costs no read, no row and no feed
//! line. Split from mod.rs at its 300-line wall.

/// The kinds a measurement reads, one bit per kind code. Kind 4's way
/// (h) reads kind 0's candidates (ruling L5), so kind 0 is measured
/// whenever kind 4 is on, and its rows are dropped when kind 0 is off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct On(pub u8);

impl On {
    /// Every kind: the instruments' reading.
    pub const ALL: On = On(0b1_1111);

    pub fn has(self, kind: u8) -> bool {
        self.0 >> kind & 1 == 1
    }

    /// Kinds 1 and 2 read the flow judgment (ways (u) and (d)).
    pub fn flowed(self) -> bool {
        self.has(1) || self.has(2)
    }

    /// Kinds 1-4 read the units, so the sides are lowered.
    pub(super) fn lowered(self) -> bool {
        self.0 & 0b1_1110 != 0
    }
}
