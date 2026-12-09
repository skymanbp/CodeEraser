//! The cancel/1 leg of the measurement (plan v2.36 step 5): the rows
//! the core judges, the request, and the reply consumed back into row
//! indices. Rust computes no policy here — which rows are sites, the
//! per-kind counts and the budget condition come back on the wire; the
//! request and reply shell is the budgeted families' (corelink::judged,
//! shared with tombstone/2). Every failure is a NAMED non-judgment,
//! never conflated with "no sites" (A9f).

use super::{KIND_COMMENTED, KIND_SHELL, Measured};
use crate::corelink::Link;
use crate::corelink::judged;
use serde_json::Value;

/// The capability the core must offer, and the request kind.
pub const CAP: &str = "cancel/1";
pub const KIND: &str = "cancel";
/// The (capability, request kind) pair the daemon relays it by.
pub const FAMILY: (&str, &str) = (CAP, KIND);

/// One wire row: `[kind, tokens, old, new, extra]`.
pub type WireRow = [u64; 5];

/// The core's judgment of one measurement: the site rows by index, the
/// site count of each kind, whether the declared budget is exceeded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Judged {
    pub sites: Vec<usize>,
    pub commented: usize,
    pub switched: usize,
    pub overridden: usize,
    pub inverse: usize,
    pub shell: usize,
    pub over: bool,
}

impl Judged {
    /// Each kind's code and its site count, in kind order (CE.Cancel's
    /// `kindNames`).
    pub fn by_kind(&self) -> [(u8, usize); 5] {
        [
            (KIND_COMMENTED, self.commented),
            (super::switched::KIND, self.switched),
            (super::overridden::KIND, self.overridden),
            (super::inverse::KIND, self.inverse),
            (KIND_SHELL, self.shell),
        ]
    }
}

/// The wire rows, in the measurement's order (row index is identity).
pub fn rows(m: &Measured) -> Vec<WireRow> {
    m.rows
        .iter()
        .map(|r| [u32::from(r.kind), r.tokens, r.old, r.new, r.extra].map(u64::from))
        .collect()
}

/// One request over a link past its handshake, behind the capability
/// gate (a core without the family is skew, corelink::skew, named).
pub fn ask(link: &mut Link, rows: &[WireRow], budget: Option<u32>) -> Result<Value, String> {
    let body = judged::budget_body(rows, budget);
    Ok(judged::ask(link, CAP, KIND, body)?)
}

/// The reply, consumed: a degraded reply is a named non-judgment; a site
/// table outside the rows sent, per-kind counts that disagree with the
/// kinds of the sites, or an `over` that is no boolean are wire skew.
pub fn consume(reply: &Value, sent: &[WireRow]) -> Result<Judged, String> {
    judged::degraded(reply)?;
    let sites = judged::sites(reply, sent.len())?;
    let of = |kind: u8| {
        sites
            .iter()
            .filter(|&&i| sent[i][0] == u64::from(kind))
            .count()
    };
    let judged = Judged {
        commented: judged::count(reply, "commented")?,
        switched: judged::count(reply, "switched")?,
        overridden: judged::count(reply, "overridden")?,
        inverse: judged::count(reply, "inverse")?,
        shell: judged::count(reply, "shell")?,
        over: judged::flag(reply, "over")?,
        sites: Vec::new(),
    };
    if judged.by_kind().iter().any(|&(kind, n)| n != of(kind)) {
        return Err("wire skew: the per-kind counts disagree with the site table".into());
    }
    Ok(Judged { sites, ..judged })
}

/// The whole leg over one link: rows sent, reply consumed.
pub fn judge(link: &mut Link, m: &Measured, budget: Option<u32>) -> Result<Judged, String> {
    let rows = rows(m);
    consume(&ask(link, &rows, budget)?, &rows)
}

#[cfg(test)]
#[path = "../../tests/unit/cancel/wire.rs"]
mod tests;
