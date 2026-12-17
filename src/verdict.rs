//! Verdict kinds and their order (section 4.3).

/// Ordered from best to worst: the worst wins in derived verdicts (G22).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VerdictKind {
    Pass,
    Unknown,
    Error,
    Fail,
}

impl VerdictKind {
    pub fn name(self) -> &'static str {
        match self {
            VerdictKind::Pass => "PASS",
            VerdictKind::Fail => "FAIL",
            VerdictKind::Unknown => "UNKNOWN",
            VerdictKind::Error => "ERROR",
        }
    }

    pub fn parse(text: &str) -> Option<VerdictKind> {
        Some(match text {
            "PASS" => VerdictKind::Pass,
            "FAIL" => VerdictKind::Fail,
            "UNKNOWN" => VerdictKind::Unknown,
            "ERROR" => VerdictKind::Error,
            _ => return None,
        })
    }
}
