//! Client↔daemon wire protocol (ADR-003): NDJSON lines over a local
//! socket (Windows named pipe / Unix domain socket). SemVer major
//! mismatch makes the daemon reply `restart` and exit — the client
//! respawns it from its own (newer) binary.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Daemon protocol version — independent of the ce-core handshake
/// proto (contracts/VERSIONING.md governs both). 0.2.0 added the
/// four-class forwarding; 1.0.0 = the M4 content finalization stamp,
/// aligned with the handshake proto (no shape change); 1.1.0 adds
/// the additive hello.token (auth.rs — a pre-1.1.0 line still
/// parses, and gets the unauthorized refusal); 2.0.0 (I round D8,
/// 2026-08-24, the user's "delete it now") drops hello_ok.version —
/// no client ever read it (the negotiation rides `proto`; the binary
/// a respawn needs is the client's own) — and a removed field is a
/// major, so a 1.x client meets `restart` and respawns; 2.1.0 (plan
/// v2.27 step 4) adds the `tombstone` request — additive: a 2.1.0
/// client asks a 2.0.0 daemon to leave (client.rs `stale`, same major
/// and older minor) before it ever sends one; 2.2.0 (plan v2.31 step
/// 5) adds the `flow` request the same additive way; 2.3.0 (plan v2.32
/// step 5) adds the `document` request — the guard's sentences, laid
/// out by the core over the daemon's held link — the same way; 2.4.0
/// (v2.35 guard lane) adds the `relocate` request (the duplicate
/// class's relocation stage, relocate/1) and the probe reply's
/// additive `at` per match, and the `reindex` request (the session's
/// own writes become probe candidates at PostToolUse), the same way;
/// 2.5.0 (plan v2.36 step 3) widens the `tombstone` request's rows to
/// either width — every 2.4.0 request still parses and means what it
/// meant (additive: DAEMON.md §4), and a 2.5.0 client never sends its
/// wider rows to an older daemon (§2's stale route replaces it first);
/// 2.6.0 (plan v2.36 step 5) adds the `cancel` request the same
/// additive way.
pub const DAEMON_PROTO: &str = "2.6.0";

/// The flow/1 request's four integer tables, exactly as
/// `flow::wire::body` assembles them (a unit's rows led by its request
/// index): the hook deserializes that body into this, the daemon
/// serializes it back — one assembly, and only integers cross.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowTables {
    pub units: Vec<Vec<i64>>,
    pub stmts: Vec<Vec<i64>>,
    pub vars: Vec<Vec<i64>>,
    pub uses: Vec<Vec<i64>>,
}

// Clone: the client's deadline wrapper moves the request into the
// worker thread that owns the connection (plan v2.16-era #85 close);
// plain data, zero wire meaning.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    /// First line on every connection — and since 1.1.0 the ONLY
    /// line an unauthorized connection gets to send: `token` must
    /// match the served root's .ce/daemon.token (auth.rs), checked
    /// BEFORE the major so a tokenless skew line cannot exit the
    /// daemon at will.
    Hello {
        proto: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        token: String,
    },
    Ping,
    /// Run the dedup pipeline on the daemon's project root.
    Dedup {
        min_tokens: Option<usize>,
        #[serde(default)]
        min_distinct: Option<usize>,
    },
    /// M3 cheap gate: verified T1/T2 matches for content about to be
    /// written to `file_path` (excluded from matching). No refresh.
    Probe {
        file_path: String,
        content: String,
    },
    /// M4 judgment: four-classify the given (before, after) path
    /// pairs of the daemon's root, working tree vs HEAD, via the
    /// daemon-owned ce-core link. Content is read daemon-side; only
    /// paths cross this socket.
    FourClass {
        pairs: Vec<(Option<String>, Option<String>)>,
    },
    /// The tombstone verdict (plan v2.27): the measuring hook's rows
    /// and the declared budget, judged over the daemon-owned core link
    /// (tombstone/2). A row is [kind, marks, erasedNames] (a 2.4.0
    /// client) or [kind, marks, names, negs, source] (2.5.0); the daemon
    /// forwards them as sent and the core reads the width. Only
    /// integers cross this socket; the hook re-labels the reply's
    /// indices.
    Tombstone {
        rows: Vec<Vec<u64>>,
        budget: Option<u32>,
    },
    /// The cancel verdict (plan v2.36 step 5): the measuring hook's
    /// rows `[kind, tokens, old, new, extra]`, the budget and (step 7,
    /// additive inside the unreleased 2.6.0: absent reads as none) each
    /// kind's tier knob `[kind + 1, tier code]`, judged over the
    /// daemon-owned core link (cancel/1). Only integers cross this
    /// socket.
    Cancel {
        rows: Vec<Vec<u64>>,
        budget: Option<u32>,
        #[serde(default)]
        tiers: Vec<[u64; 2]>,
    },
    /// The flow verdict (plan v2.31 step 5): one side of a write's
    /// lowered units, judged over the daemon-owned core link (flow/1).
    /// The hook places the reply's findings through its own legend.
    Flow(FlowTables),
    /// A document request (plan v2.32 step 5): the PreToolUse guard's
    /// `guard` family — rule codes and numbers as rows, strings as
    /// references — forwarded as the hook built it over the
    /// daemon-owned core link (document/1); the hook binds the reply's
    /// lines through its own strings.
    Document {
        body: serde_json::Value,
    },
    /// The relocation stage (v2.35 guard lane, GD4): one
    /// `[occHead, occNow]` row per match a would-refuse write has,
    /// judged over the daemon-owned core link (relocate/1). Only
    /// integers cross this socket.
    Relocate {
        rows: Vec<[u64; 2]>,
    },
    /// The PostToolUse re-measure (v2.35 guard lane, GD7): the one file
    /// a write the hook saw just landed, refreshed in the shared index
    /// by the per-file refresh a whole run performs — so the next probe
    /// meets the session's own writes. Never builds or rebuilds an
    /// index; the client asks only a daemon already running.
    Reindex {
        file_path: String,
    },
    Shutdown,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    HelloOk {
        proto: String,
    },
    /// Version skew: the daemon exits after this reply; the client
    /// respawns a fresh daemon from its own binary.
    Restart {
        reason: String,
    },
    Pong {
        uptime_ms: u64,
    },
    DedupReport {
        report: serde_json::Value,
    },
    ProbeReport {
        matches: serde_json::Value,
        elapsed_ms: u64,
    },
    /// Four-class totals + relocations (fourclass::session shape).
    /// Degradation is inside the report, never silent (A9f).
    FourClassReport {
        report: serde_json::Value,
    },
    /// The raw tombstone.result, or a degraded object naming why there
    /// is none (`{"degraded": true, "reason": …}`) — never silent (A9f).
    TombstoneReport {
        reply: serde_json::Value,
    },
    /// The raw cancel.result, or the same degraded object (A9f).
    CancelReport {
        reply: serde_json::Value,
    },
    /// The raw flow.result, or the same degraded object (A9f).
    FlowReport {
        reply: serde_json::Value,
    },
    /// The raw document.result, or the same degraded object (A9f).
    DocumentReport {
        reply: serde_json::Value,
    },
    /// The raw relocate.result, or the same degraded object (A9f).
    RelocateReport {
        reply: serde_json::Value,
    },
    /// `{"refreshed": bool}` (false = the stored bytes already
    /// matched), `{"skipped": "<why>"}` (not this index's file, or no
    /// current index to touch), or `{"degraded": "<error>"}`.
    ReindexReport {
        report: serde_json::Value,
    },
    Error {
        message: String,
    },
    Bye,
}

/// Socket name = hash of the canonicalized project root (one daemon
/// per project; credentials are the local user, per ADR-003).
pub fn socket_name(root: &Path) -> String {
    let canon = std::fs::canonicalize(root)
        .unwrap_or_else(|_| root.to_path_buf())
        .display()
        .to_string();
    format!(
        "ce-daemon-{:016x}",
        crate::dedup::tokens::fnv1a(canon.as_bytes())
    )
}

pub fn major(v: &str) -> Option<u64> {
    v.split('.').next().and_then(|s| s.parse().ok())
}

/// (major, minor) for the client's staleness ordering (client.rs);
/// None for unparseable — which Option's Ord ranks below every
/// parsed pair, so garbage protos read as stale, never as current.
pub fn major_minor(v: &str) -> Option<(u64, u64)> {
    let mut parts = v.split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}
