//! Per-ought state in `.oughta/rigs/<name>/state/` (section 8).

use crate::drift::{Assessment, Workspace};
use crate::verdict::VerdictKind;

/// The last reading of an ought, as far as verdicts go.
#[derive(Debug, Clone)]
pub struct Last {
    pub kind: VerdictKind,
    pub reason: String,
    pub read_at: jiff::Timestamp,
}

/// The verdict in `last.json`, if it counts: taken under the hashes computed now (section 8).
pub fn last_that_counts(_ws: &Workspace, _i: usize, _a: &Assessment) -> Option<Last> {
    None
}
