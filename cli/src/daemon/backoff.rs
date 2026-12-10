//! The daemon's retry budget for its core link (7.0.0, O63), split
//! from judge.rs: a doubling wait between spawn attempts, capped at
//! BACKOFF_CAP, that never closes for good (judge.rs says why).

use std::time::{Duration, Instant};

/// First wait after a failure; each further consecutive failure
/// doubles it.
pub(crate) const BACKOFF_BASE: Duration = Duration::from_secs(1);
/// The longest wait between two spawn attempts.
pub(crate) const BACKOFF_CAP: Duration = Duration::from_secs(60);

/// The retry policy, pure over `Instant`s so a battery can drive it
/// without spawning anything.
#[derive(Default)]
pub(crate) struct Budget {
    pub(super) failures: u32,
    retry_at: Option<Instant>,
}

impl Budget {
    /// May an attempt be made now? Always, until a failure has set a
    /// wait; then only once the wait has run out.
    pub(crate) fn open(&self, now: Instant) -> bool {
        self.retry_at.is_none_or(|at| now >= at)
    }

    /// Record one failure; returns the wait before the next attempt.
    pub(crate) fn failed(&mut self, now: Instant) -> Duration {
        self.failures = self.failures.saturating_add(1);
        let wait = Self::backoff(self.failures);
        self.retry_at = Some(now + wait);
        wait
    }

    /// Record a successful open: Some(failed attempts) when the link
    /// had been lost, None when nothing was ever wrong.
    pub(crate) fn recovered(&mut self) -> Option<u32> {
        self.retry_at = None;
        let n = std::mem::take(&mut self.failures);
        (n > 0).then_some(n)
    }

    /// BACKOFF_BASE · 2^(failures−1), capped — the exponent saturates
    /// so a daemon that has failed for a year still computes.
    pub(crate) fn backoff(failures: u32) -> Duration {
        let shift = failures.saturating_sub(1).min(16);
        BACKOFF_CAP.min(BACKOFF_BASE * (1u32 << shift))
    }
}
