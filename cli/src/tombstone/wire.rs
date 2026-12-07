//! The tombstone/2 leg of the measurement (plan v2.27 step 4; the
//! width-5 row since plan v2.36 step 3): the rows the core judges, the
//! request, and the reply consumed back into places. Rust computes no
//! policy here — which rows are sites, which of them only an
//! instruction made, the label / prose split and both budget conditions
//! all come back on the wire (ADR-008 fifth instalment); this side
//! re-labels the indices it sent. Every failure is a NAMED
//! non-judgment, never conflated with "no sites" (A9f).

use super::Findings;
use crate::corelink::{Link, judged};
use serde_json::{Value, json};

/// The capability the core must offer, and the request kind.
pub const CAP: &str = "tombstone/2";
pub const KIND: &str = "tombstone";

/// The core's judgment of one measurement: the site rows by index,
/// their split, whether the declared budget is exceeded by the erased
/// sites (`over`); the sites only an instruction made (`instructed`, a
/// subsequence of `sites`), whether they exceed the budget, and the
/// avoided names mentioned bare (counted, never sites).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Judged {
    pub sites: Vec<usize>,
    pub label: usize,
    pub prose: usize,
    pub over: bool,
    pub instructed: Vec<usize>,
    pub over_instructed: bool,
    pub avoid_bare: usize,
}

/// A judgment, or the named reason there is none: no core, a core
/// without the family, a degraded reply, wire skew.
pub type Judgment = Result<Judged, String>;

/// One wire row: `[kind, marks, names, negs, source]`.
pub type WireRow = [u64; 5];

/// The wire rows, one per candidate in the measurement's order (row
/// index is identity on the wire): the measured negations and the or of
/// the sources of the names the row binds (0 iff it binds none, the
/// core's tie).
pub fn rows(f: &Findings) -> Vec<WireRow> {
    f.rows
        .iter()
        .map(|r| {
            [
                r.kind as u64,
                r.marks as u64,
                r.names as u64,
                r.negs as u64,
                u64::from(r.source),
            ]
        })
        .collect()
}

/// The request body: the rows, and the budget as knob 0 when declared
/// (absent = the core evaluates no condition). The rows are forwarded
/// as given: the daemon relays a client's rows of either width.
pub fn body<R: serde::Serialize>(rows: &[R], budget: Option<u32>) -> Value {
    let knobs: Vec<[u64; 2]> = budget.map(|b| [0, u64::from(b)]).into_iter().collect();
    json!({ "rows": rows, "knobs": knobs })
}

/// One request over a link past its handshake, behind the capability
/// gate (a core without the family is skew, corelink::skew, named).
pub fn ask(link: &mut Link, rows: &[WireRow], budget: Option<u32>) -> Result<Value, String> {
    Ok(judged::ask(link, CAP, KIND, body(rows, budget))?)
}

/// The reply, consumed: a degraded reply is a named non-judgment; a
/// site table that is not an ascending subsequence of the rows sent,
/// counts that do not add up to it, or an `over` that is no boolean
/// are wire skew (an absent `over` once read as "not over" — a malformed
/// reply is never a healthy one); so is an instructed table that is not
/// an ascending subsequence of the sites, an `instructed` count that
/// disagrees with it, or an `overInstructed` that is no boolean; the
/// rest is relayed as the core said. No rows sent means no width: the
/// core's reply is the narrow one and the instructed keys stay empty.
pub fn consume(reply: &Value, sent: usize) -> Judgment {
    judged::degraded(reply)?;
    let sites: Vec<usize> = judged::table(reply, "sites")?;
    let ascending = sites.windows(2).all(|w| w[0] < w[1]);
    if !ascending || sites.iter().any(|&i| i >= sent) {
        return Err("wire skew: sites must ascend within the rows sent".into());
    }
    let (label, prose) = (
        judged::count(reply, "label")?,
        judged::count(reply, "prose")?,
    );
    if label + prose != sites.len() {
        return Err("wire skew: counts disagree with the site table".into());
    }
    let narrow = Judged {
        over: flag(reply, "over")?,
        ..Judged::default()
    };
    if sent == 0 {
        // An empty table has no width: the core answers it narrow.
        return Ok(narrow);
    }
    Ok(Judged {
        label,
        prose,
        ..instructed(reply, sites, narrow.over)?
    })
}

/// A width-5 reply's instructed half over its checked site table: the
/// instructed table ascending within the sites, its count agreeing,
/// `overInstructed` a boolean, `avoidBare` a count.
fn instructed(reply: &Value, sites: Vec<usize>, over: bool) -> Judgment {
    let instructed: Vec<usize> = judged::table(reply, "instructed")?;
    if !subsequence(&instructed, &sites) {
        return Err("wire skew: instructed must ascend within the sites".into());
    }
    if judged::count(reply, "instructed")? != instructed.len() {
        return Err("wire skew: the instructed count disagrees with its table".into());
    }
    Ok(Judged {
        sites,
        over,
        instructed,
        over_instructed: flag(reply, "overInstructed")?,
        avoid_bare: judged::count(reply, "avoidBare")?,
        ..Judged::default()
    })
}

/// A reply's boolean, by key; absent or of another type is skew.
fn flag(reply: &Value, key: &str) -> Result<bool, String> {
    reply[key]
        .as_bool()
        .ok_or_else(|| format!("{key} missing or not a boolean"))
}

/// Whether `part` ascends strictly and every entry is one of `whole`'s.
fn subsequence(part: &[usize], whole: &[usize]) -> bool {
    part.windows(2).all(|w| w[0] < w[1]) && part.iter().all(|i| whole.contains(i))
}

/// The whole leg over one link: rows sent, reply consumed.
pub fn judge(link: &mut Link, f: &Findings, budget: Option<u32>) -> Judgment {
    let rows = rows(f);
    consume(&ask(link, &rows, budget)?, rows.len())
}

#[cfg(test)]
#[path = "../../tests/unit/tombstone/wire.rs"]
mod tests;
