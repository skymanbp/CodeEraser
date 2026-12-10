//! The flow judgment kinds 1 (u) and 2 (d) read (plan v2.36 step 6,
//! design booklet docs/reference/residue-track.md §5): each side's
//! flow/1 findings, placed through the side's own lowering — the
//! judgment the flow leg makes, asked once per side and shared
//! (crate::cancel::measure_with). Only the placed findings cross into
//! this module; which findings exist is the core's.

use crate::corelink::Link;
use crate::flow::lower::Lowered;
use crate::flow_report::Placed;

/// The flow judgment of one side over a core link (flow/1, the request
/// the flow face sends), placed through that side's lowering — the
/// judge crate::cancel::measure_with asks once per side.
pub fn over(link: &mut Link) -> impl FnMut(&Lowered) -> Result<Vec<Placed>, String> + '_ {
    move |side| {
        let verdict = crate::flow::wire::judge(link, std::slice::from_ref(side))?;
        let found = verdict.findings.iter();
        Ok(found
            .filter_map(|(_, nth, f)| crate::flow_report::place(side, *nth, f))
            .collect())
    }
}

/// A judgment the caller already made of both sides of one pair (a hook's
/// flow leg asks it once per side and the cancel leg reads the same
/// one), handed out in the order crate::cancel::measure_with asks:
/// the before side, then the after side.
pub fn given(
    found: Result<Findings, String>,
) -> impl FnMut(&Lowered) -> Result<Vec<Placed>, String> {
    let mut sides = match found {
        Ok(f) => vec![Ok(f.after), Ok(f.before)],
        Err(why) => vec![Err(why.clone()), Err(why)],
    };
    move |_| {
        sides
            .pop()
            .unwrap_or_else(|| Err("flow judgment asked past both sides".into()))
    }
}

/// One pair's flow findings, before and after.
#[derive(Default)]
pub struct Findings {
    pub before: Vec<Placed>,
    pub after: Vec<Placed>,
}

/// A flow kind's code by its catalogue name (flow_report::kinds).
pub fn code(name: &str) -> Option<u8> {
    let at = crate::flow_report::kinds()
        .iter()
        .position(|k| k.name == name)?;
    u8::try_from(at).ok()
}

impl Findings {
    /// One side's findings of one kind.
    pub fn of<'f>(side: &'f [Placed], name: &str) -> impl Iterator<Item = &'f Placed> + 'f {
        let kind = code(name);
        side.iter().filter(move |p| Some(p.kind) == kind)
    }

    /// The 0-based lines an `unreachable` run of the side covers.
    pub fn unreachable_lines(side: &[Placed]) -> Vec<usize> {
        let mut lines: Vec<usize> = Findings::of(side, "unreachable")
            .flat_map(lines_of)
            .collect();
        lines.sort_unstable();
        lines.dedup();
        lines
    }
}

/// A finding's 0-based lines.
pub fn lines_of(p: &Placed) -> std::ops::RangeInclusive<usize> {
    let first = (p.line as usize).saturating_sub(1);
    let last = (p.line_end.max(p.line) as usize).saturating_sub(1);
    first..=last
}
/// The flow judgment as kinds 1 and 2 read it; an unavailable one is
/// counted, with its first reason.
pub(super) fn read(
    flow: Option<Result<Findings, String>>,
    out: &mut super::Measured,
) -> Option<Findings> {
    match flow? {
        Ok(found) => Some(found),
        Err(why) => {
            out.flow_unread += 1;
            out.flow_why.get_or_insert(why);
            None
        }
    }
}
