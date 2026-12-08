//! Every sentence the PreToolUse guard speaks, said by the core (plan
//! v2.32 step 5, ruling R7; design booklet
//! docs/reference/authority-track.md §6). A rule that fired leaves a
//! `Said` — its code, its numbers and its strings; the hook decides
//! the tier, then asks ONE `guard` document over the daemon's held
//! link (`Request::Document`, daemon proto 2.3.0) with every rule as a
//! `say` row and every string by its reference class (`Request::text`,
//! plan v2.33 W7), and joins the lines the core spelled as the
//! decision's reason. The sentences and both languages are the core's
//! (`CE.Text.Guard`); the decision stays this side's. A core the hook
//! cannot reach, or a reply it cannot read, still decides — the
//! sentence then is the one English fallback, which names the rules
//! and why the core did not phrase them.

use crate::cancel::leg::Place;
use crate::daemon::client;
use crate::daemon::proto::Request;
use crate::document::{self, lines};
use crate::tombstone::Row;
use serde_json::Value;
use std::path::Path;

pub(super) use super::zone::Fence;

mod rows;
pub(super) use rows::Match;
use rows::{budget_code, n, push, shown_rows};

/// A rule that spoke, with what its sentence names.
pub(super) enum Said {
    /// The T1/T2 rule: the write duplicates `regions` indexed regions,
    /// the first three shown.
    Duplicate {
        file: String,
        regions: usize,
        top: Vec<Match>,
    },
    /// The hard budget: the write grows the file past its class line
    /// (GD1) — from `before` lines (None = the file did not exist) to
    /// `lines`; `kind` is never `Carried` here (a carried write is not
    /// refused).
    OverBudget {
        file: String,
        lines: usize,
        cap: usize,
        fence: Fence,
        before: Option<usize>,
        kind: super::zone::Budget,
    },
    /// The graded zone (v2.7 ①, opt-in): under the hard line, `permille`
    /// into (soft, cap].
    Zone {
        file: String,
        lines: usize,
        permille: usize,
        soft: usize,
        cap: usize,
    },
    /// The tombstone class: the core judged `sites` past the budget,
    /// the first three shown (their kind code = tombstone::Kind, the
    /// core's `kindNames` order).
    Tombstone {
        sites: usize,
        budget: u32,
        fence: Fence,
        shown: Vec<Row>,
    },
    /// The tombstone class's sites only an instruction made (plan v2.36
    /// step 3): `sites` of them, the first three shown, what the
    /// instructions asked (1 remove, 2 avoid, 3 both).
    TombstoneInstructed {
        sites: usize,
        kinds: u8,
        shown: Vec<Row>,
    },
    /// The cancel class past its budget (plan v2.36 step 5): one kind's
    /// `sites`, the first three shown — said through its own table.
    Cancel {
        kind: u8,
        sites: usize,
        budget: u32,
        fence: Fence,
        shown: Vec<Place>,
    },
    /// The flow class: `novel` new findings, the first one named.
    FlowNovel {
        file: String,
        novel: usize,
        unit: String,
        kind: u8,
        line: u32,
    },
    /// Fail-open, but never silent: a ce.toml that will not parse.
    ConfigUnreadable(String),
}

impl Said {
    /// The rule's code, the catalogue's key for its sentence.
    fn code(&self) -> &'static str {
        match self {
            Said::Duplicate { .. } => "duplicate",
            Said::OverBudget { .. } => "over_budget",
            Said::Zone { .. } => "graded_zone",
            Said::Tombstone { .. } => "tombstone_over",
            Said::TombstoneInstructed { .. } => "tombstone_instructed",
            Said::Cancel { .. } => "cancel",
            Said::FlowNovel { .. } => "flow_novel",
            Said::ConfigUnreadable(_) => "config_unreadable",
        }
    }
}

/// The sentences of every rule in `said`, in order, joined as one
/// reason — the core's, or the fallback.
pub(super) fn phrase(root: &Path, said: &[Said]) -> String {
    spoken(root, said).unwrap_or_else(|why| fallback(said, &why))
}

/// The one English sentence the hook says when the core did not phrase
/// the rules (a program-error line, not a catalogue sentence). It names
/// the rules that fired and claims no decision: the decision is the
/// hook's own allow / ask / deny channel, one spelling for every tier.
fn fallback(said: &[Said], why: &str) -> String {
    let codes: Vec<&str> = said.iter().map(Said::code).collect();
    format!(
        "ce: rule {} fired; the core could not phrase the reason: {why}",
        codes.join(", ")
    )
}

fn spoken(root: &Path, said: &[Said]) -> Result<String, String> {
    let strings = Strings::of(said);
    let request = Request::Document {
        body: strings.body(),
    };
    let reply = client::relay(root, &request)?;
    crate::corelink::judged::degraded(&reply)?;
    let (lines, _) = lines::spelled_lines(&reply).map_err(|e| e.to_string())?;
    let texts: Vec<String> = lines.into_iter().map(|l| l.text).collect();
    Ok(texts.join(" "))
}

/// The request's tables and the strings its references name.
#[derive(Default)]
struct Strings {
    files: Vec<String>,
    match_files: Vec<String>,
    place_files: Vec<String>,
    units: Vec<String>,
    cancel_say: Vec<[i64; 6]>,
    cancel_places: Vec<[i64; 2]>,
    errors: Vec<String>,
    say: Vec<[i64; 7]>,
    matches: Vec<[i64; 4]>,
    places: Vec<[i64; 3]>,
}

impl Strings {
    fn of(said: &[Said]) -> Self {
        let mut s = Strings::default();
        for x in said {
            if let Said::Cancel {
                kind,
                sites,
                budget,
                fence,
                shown,
            } = x
            {
                let rows = shown.iter().map(|p| (&p.file, [0, n(p.line)]));
                let first = shown_rows(&mut s.cancel_places, &mut s.place_files, rows);
                let (k, b, f) = (i64::from(*kind), i64::from(*budget), *fence as i64);
                s.cancel_say
                    .push([k, n(*sites), b, f, first, n(shown.len())]);
                continue;
            }
            let row = s.row(x);
            s.say.push(row);
        }
        s
    }

    /// One `say` row: [rule, a, b, c, d, e, f] (CE.Guard.Document).
    fn row(&mut self, said: &Said) -> [i64; 7] {
        match said {
            Said::Duplicate { .. } | Said::Tombstone { .. } | Said::TombstoneInstructed { .. } => {
                self.listed(said)
            }
            Said::Cancel { .. } => unreachable!("Strings::of tables it apart"),
            Said::OverBudget {
                file,
                lines,
                cap,
                fence,
                before,
                kind,
            } => {
                let f = push(&mut self.files, file);
                let b = before.map_or(0, n);
                let k = budget_code(*kind, before.is_some());
                [1, f, n(*lines), n(*cap), *fence as i64, b, k]
            }
            Said::Zone {
                file,
                lines,
                permille,
                soft,
                cap,
            } => {
                let f = push(&mut self.files, file);
                [2, f, n(*lines), n(*permille), n(*soft), n(*cap), 0]
            }
            Said::FlowNovel {
                file,
                novel,
                unit,
                kind,
                line,
            } => {
                let (f, u) = (push(&mut self.files, file), push(&mut self.units, unit));
                [4, f, n(*novel), u, i64::from(*kind), i64::from(*line), 0]
            }
            Said::ConfigUnreadable(e) => [5, push(&mut self.errors, e), 0, 0, 0, 0, 0],
        }
    }

    /// The `say` row of a rule that shows a list (the duplicate's
    /// matches, the tombstone's sites), the list's rows pushed first.
    fn listed(&mut self, said: &Said) -> [i64; 7] {
        match said {
            Said::Duplicate { file, regions, top } => {
                let rows = top.iter().map(|m| (&m.file, [0, m.start, m.end, m.tokens]));
                let first = shown_rows(&mut self.matches, &mut self.match_files, rows);
                let f = push(&mut self.files, file);
                [0, f, n(*regions), first, n(top.len()), 0, 0]
            }
            Said::Tombstone {
                sites,
                budget,
                fence,
                shown,
            } => {
                let first = self.places_of(shown);
                let (b, fence) = (i64::from(*budget), *fence as i64);
                [3, n(*sites), b, fence, first, n(shown.len()), 0]
            }
            Said::TombstoneInstructed {
                sites,
                kinds,
                shown,
            } => {
                let first = self.places_of(shown);
                [6, n(*sites), i64::from(*kinds), first, n(shown.len()), 0, 0]
            }
            _ => unreachable!("only the rules that show a list reach here"),
        }
    }

    /// The tombstone sites shown, as place rows; the first one's index.
    fn places_of(&mut self, shown: &[Row]) -> i64 {
        let rows = shown
            .iter()
            .map(|p| (&p.file, [0, n(p.line), p.kind as i64]));
        shown_rows(&mut self.places, &mut self.place_files, rows)
    }

    /// The request: the tables, and the strings the references name,
    /// one list per class (the cancel class's optional tables only when
    /// it speaks, its files on `place_file`).
    fn body(self) -> Value {
        let mut req = document::Request::new("guard");
        if !self.cancel_say.is_empty() {
            req = req.rows("cancel_say", &self.cancel_say);
            req = req.rows("cancel_places", &self.cancel_places);
        }
        req.range("files", self.files.len())
            .range("matches", self.matches.len())
            .range("places", self.place_files.len())
            .range("units", self.units.len())
            .range("errors", self.errors.len())
            .rows("say", &self.say)
            .rows("matches", &self.matches)
            .rows("places", &self.places)
            .text("file", self.files)
            .text("match_file", self.match_files)
            .text("place_file", self.place_files)
            .text("unit", self.units)
            .text("error", self.errors)
            .body()
    }
}

#[cfg(test)]
#[path = "../../tests/unit/guard/speech.rs"]
mod tests;
