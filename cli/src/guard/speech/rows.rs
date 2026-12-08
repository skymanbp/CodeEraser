//! The `say` rows' small helpers (split from speech.rs at plan v2.36
//! step 3, ahead of the 300-line wall): counts as row integers, the
//! shown lists as rows, a refused budget write's kind code, a
//! string's reference index; the probe's match as a `say` row reads it.

/// One duplicated region the probe matched.
pub(in crate::guard) struct Match {
    pub file: String,
    pub start: i64,
    pub end: i64,
    pub tokens: i64,
}

/// A count or a line as a row integer.
pub(super) fn n(x: usize) -> i64 {
    i64::try_from(x).unwrap_or(i64::MAX)
}

/// A shown list as rows, each row's first column its path's index in
/// `paths` (the matches, the judged sites); the first row's index.
pub(super) fn shown_rows<'a, const N: usize>(
    rows: &mut Vec<[i64; N]>,
    paths: &mut Vec<String>,
    items: impl Iterator<Item = (&'a String, [i64; N])>,
) -> i64 {
    let first = n(rows.len());
    for (path, mut row) in items {
        row[0] = push(paths, path);
        rows.push(row);
    }
    first
}

/// The `say` row's kind column for a refused budget write
/// (CE.Guard.Document): 0 a crossing of an existing file, 1 a growth of
/// a file already past the line, 2 the size before could not be read
/// (the one-number sentence), 3 a crossing by a file the write creates.
pub(super) fn budget_code(kind: crate::guard::zone::Budget, existed: bool) -> i64 {
    use crate::guard::zone::Budget;
    match (kind, existed) {
        (Budget::Crossing, true) => 0,
        (Budget::Growth, _) => 1,
        (Budget::Unread, _) => 2,
        (Budget::Crossing, false) => 3,
        (Budget::Carried, _) => unreachable!("a carried write is never refused"),
    }
}

/// A string's index in `list`, once pushed.
pub(super) fn push(list: &mut Vec<String>, s: &str) -> i64 {
    list.push(s.to_string());
    n(list.len() - 1)
}
