//! What the Stop audit and the git-hook faces say, said by the core
//! (plan v2.32 step 5, ruling R7; design booklet
//! docs/reference/authority-track.md §6): one `audit` document over the
//! audit's own link (verdict::open) — the face, the counts and the
//! verdicts as facts and rows, every path a reference — answered with
//! the lines the face prints and `exit.fail`, the block / refuse bit.
//! The sentences and both languages are the core's (`CE.Text.Audit`),
//! and so is the spelling: the paths and the three single strings ride
//! the request and every line comes back whole (plan v2.33 W7).
//! A core the face cannot reach, or a reply it cannot read, still
//! decides by the local rule (`blocked`); the line then is the one
//! English fallback, which names the rules and why the core did not
//! phrase them.

use super::cancel::Leg as CancelLeg;
use super::tombstone::Leg;
use super::verdict::Verdict;
use crate::corelink::Link;
use crate::document;
use crate::document::lines::{Line, Stream};

/// The faces, by their code in the request.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Face {
    Stop,
    Precommit,
    Commitmsg,
}

impl Face {
    pub(super) fn of(event: &str) -> Self {
        match event {
            "precommit" => Face::Precommit,
            "commitmsg" => Face::Commitmsg,
            _ => Face::Stop,
        }
    }

    /// The face's word in the fallback.
    fn word(self) -> &'static str {
        match self {
            Face::Stop => "audit",
            Face::Precommit => "precommit",
            Face::Commitmsg => "commitmsg",
        }
    }
}

/// One audit's outcome, as the face would say it.
pub(super) struct Said<'a> {
    pub face: Face,
    /// The change was gathered (git answered).
    pub git: bool,
    /// commitmsg's message file, when it could not be read.
    pub unreadable: Option<String>,
    /// A gated submodule's mount, when the audit is its.
    pub mount: Option<&'a str>,
    /// The guard's tier.
    pub mode: &'a str,
    pub changed: usize,
    pub net: i64,
    /// The duplicate verdict (None = it degraded).
    pub dups: Option<&'a Verdict>,
    /// The tombstone leg (None = no leg).
    pub tomb: Option<&'a Leg>,
    /// The cancel leg (None = every kind is off, or no leg).
    pub cancel: Option<&'a CancelLeg>,
    /// The Stop face's summary since the session's previous Stop (plan
    /// v2.36 step 7): [writes probed, writes refused, duplicate blocks,
    /// what that count is (`verdict::DupState`)]; None on the git-hook
    /// faces.
    pub stop: Option<[usize; 4]>,
}

impl Said<'_> {
    /// A face whose change git could not gather.
    pub(super) fn bare(face: Face) -> Said<'static> {
        Said {
            face,
            git: false,
            unreadable: None,
            mount: None,
            mode: "observe",
            changed: 0,
            net: 0,
            dups: None,
            tomb: None,
            cancel: None,
            stop: None,
        }
    }

    fn dup_blocks(&self) -> bool {
        self.mode == "deny" && self.dups.is_some_and(|v| v.fail)
    }

    fn tomb_blocks(&self) -> bool {
        self.tomb.is_some_and(Leg::blocks)
    }

    fn cancel_blocks(&self) -> bool {
        self.cancel.is_some_and(CancelLeg::blocks)
    }

    /// The local rule, the core's `blocked` read the same way: a whole
    /// gathered change, and a deny-tier verdict that holds.
    pub(super) fn blocked(&self) -> bool {
        self.git
            && self.unreadable.is_none()
            && (self.dup_blocks() || self.tomb_blocks() || self.cancel_blocks())
    }

    /// Whether the Stop face has anything to say (plan v2.36 step 7): it
    /// blocks, or its summary holds a number — every warn-tier sentence
    /// needs a site the summary counts, so an all-zero summary is a Stop
    /// with nothing to say, and asks nothing.
    pub(super) fn speaks(&self) -> bool {
        let tomb = self
            .tomb
            .and_then(|t| t.judged.as_ref().ok())
            .map_or(0, |j| j.sites.len());
        let cancel =
            (self.cancel.and_then(|c| c.judged.as_ref().ok())).map_or(0, |j| j.sites.len());
        let counted = self.stop.map_or(0, |s| s[..3].iter().sum::<usize>());
        self.blocked() || counted + tomb + cancel > 0
    }
}

impl super::Gathered {
    /// What the face says, over this audit's change.
    pub(super) fn said<'a>(&'a self, face: Face, mount: Option<&'a str>) -> Said<'a> {
        Said {
            face,
            git: true,
            unreadable: None,
            mount,
            mode: &self.mode,
            changed: self.changed.len(),
            net: self.net_loc,
            dups: self.dups.as_ref(),
            tomb: self.tomb.as_ref(),
            cancel: self.cancel.as_ref(),
            stop: None,
        }
    }
}

/// The face's lines and its veto: the core's, over `link` (a fresh one
/// when the audit opened none), or the fallback and the local rule.
pub(super) fn spoken(link: Option<&mut Link>, said: &Said) -> (Vec<Line>, bool) {
    let mut fresh = None;
    let link = link.or_else(|| fresh.insert(super::verdict::open()).as_mut());
    asked(link, said).unwrap_or_else(|why| (vec![fallback(said, &why)], said.blocked()))
}

fn asked(link: Option<&mut Link>, said: &Said) -> Result<(Vec<Line>, bool), String> {
    let link = link.ok_or("no core")?;
    let answer = document::assemble_on(link, request(said)).map_err(|e| format!("{e:#}"))?;
    Ok((answer.lines, answer.fail))
}

/// The one English line a face says when the core did not phrase it:
/// the rules whose deny-tier verdict holds, and no decision word — the
/// decision is the exit code / the Stop's block channel.
pub(super) fn fallback(said: &Said, why: &str) -> Line {
    let codes: Vec<&str> = [
        ("duplicate", said.dup_blocks()),
        ("tombstone", said.tomb_blocks()),
        ("cancel", said.cancel_blocks()),
    ]
    .into_iter()
    .filter(|(_, held)| *held)
    .map(|(code, _)| code)
    .collect();
    let act = match said.blocked() {
        false => String::new(),
        true => format!("rule {} fired; ", codes.join(", ")),
    };
    let stream = if said.git && said.unreadable.is_none() {
        Stream::Out
    } else {
        Stream::Err
    };
    let face = said.face.word();
    let text = format!("ce {face}: {act}the core could not phrase the verdict: {why}");
    let text = match said.mount {
        Some(mount) => format!("{mount}: {text}"),
        None => text,
    };
    Line { stream, text }
}

/// The `audit` request (CE.Audit.Document's statement) and the strings
/// its references name: each shown block's two paths, each shown site's
/// path, the leg's error, the mount and the unreadable message.
fn request(said: &Said) -> document::Request {
    let tier = |t: &str| crate::config::TIERS.iter().position(|x| *x == t);
    let shown = said.dups.map_or(&[][..], |v| v.shown.as_slice());
    let blocks = blocks_of(shown);
    let sites = said.tomb.map_or(&[][..], |t| t.shown.as_slice());
    let places: Vec<[usize; 3]> = (sites.iter().enumerate())
        .map(|(i, p)| [i, p.line, p.kind as usize])
        .collect();
    let dups: Vec<[usize; 2]> = said
        .dups
        .map(|v| [v.dups, usize::from(v.fail)])
        .into_iter()
        .collect();
    let tomb: Vec<Vec<usize>> = said.tomb.map(Leg::row).into_iter().collect();
    let error: Vec<&String> = said
        .tomb
        .and_then(|t| t.judged.as_ref().err())
        .into_iter()
        .collect();
    let cancel_sites = said.cancel.map_or(&[][..], |c| c.shown.as_slice());
    let req = document::Request::new("audit")
        .range("blocks", blocks.len())
        .range("places", sites.len() + cancel_sites.len())
        .range("errors", error.len())
        .rows("net", [[said.net]])
        .rows("dups", dups)
        .rows("blocks", blocks)
        .rows("tomb", tomb)
        .rows("places", places)
        .fact("face", said.face as u8)
        .fact("git", u8::from(said.git))
        .fact("unreadable", u8::from(said.unreadable.is_some()))
        .fact("mounted", u8::from(said.mount.is_some()))
        .fact("mode", tier(said.mode).unwrap_or(0))
        .fact("changed", said.changed)
        .text_columns(
            ("block_a", "block_b"),
            shown.iter().map(|b| (&b.a_file, &b.b_file)),
        )
        .texts(
            "place_file",
            (sites.iter().map(|p| &p.file)).chain(cancel_sites.iter().map(|p| &p.file)),
        )
        .text("error", error);
    cancel_parts(optional(req, said), said, sites.len())
}

/// The shown duplicate blocks as rows [k, a start, a end, b start, b
/// end, tokens].
fn blocks_of(shown: &[crate::dedup::pairs::Block]) -> Vec<[usize; 6]> {
    (shown.iter().enumerate())
        .map(|(k, b)| [k, b.a_start, b.a_end, b.b_start, b.b_end, b.tokens])
        .collect()
}

/// The cancel leg's parts, when the class runs (plan v2.36 step 5): its
/// row, its shown sites (their files after the tombstone sites', from
/// `first`), and its error when it degraded.
fn cancel_parts(mut req: document::Request, said: &Said, first: usize) -> document::Request {
    let Some(c) = said.cancel else {
        return req;
    };
    let places: Vec<[usize; 3]> = (c.shown.iter().enumerate())
        .map(|(i, p)| [first + i, p.line, usize::from(p.kind)])
        .collect();
    req = req
        .rows("cancel", [c.row()])
        .rows("cancel_tiers", [c.tiers_row()]);
    if !places.is_empty() {
        req = req.rows("cancel_places", places);
    }
    if let Err(why) = &c.judged {
        req = req.text("cancel_error", why);
    }
    req
}

/// The request's parts a face carries only sometimes: the instructed
/// sites' row (plan v2.36 step 3), the Stop summary (step 7), the mount,
/// the unreadable message.
fn optional(mut req: document::Request, said: &Said) -> document::Request {
    if let Some(stop) = said.stop {
        req = req.rows("stop", [stop]);
    }
    if let Some(row) = said.tomb.and_then(|t| t.instructed) {
        req = req.rows("instructed", [row]);
    }
    if let Some(mount) = said.mount {
        req = req.text("mount", mount);
    }
    if let Some(message) = &said.unreadable {
        req = req.text("message", message);
    }
    req
}

#[cfg(test)]
#[path = "../../tests/unit/audit/speech.rs"]
mod tests;
