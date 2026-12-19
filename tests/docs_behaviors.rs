//! What `oughta help`, `oughta init` and audit-log validation do, what the docs teach, and
//! how oughta is packaged.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/docs_behaviors.rs"]
mod helpers;

use helpers::*;

// ---------------------------------------------------------------------------------------------
// oughta help

// ---------------------------------------------------------------------------------------------
// Audit logs

#[test]
fn audit_e0609_ended_at_not_before_started_at() {
    // An hour before it started, and 08:00Z written with an offset.
    for ended_at in ["2026-12-17T07:47:00Z", "2026-12-17T09:00:00+01:00"] {
        assert_error(
            &[(NAME, &LOG.replace("2026-12-17T09:12:41Z", ended_at))],
            &format!(
                "E0609: .oughta/audits/{NAME}: `ended_at` is {ended_at}, before `started_at` 2026-12-17T08:47:00Z. Fix the times: an audit ends after it starts"
            ),
        );
    }
    // Ending when it started, or at a later time written with an offset, is valid.
    for ended_at in ["2026-12-17T08:47:00Z", "2026-12-17T09:50:00+01:00"] {
        assert_valid(&[(NAME, &LOG.replace("2026-12-17T09:12:41Z", ended_at))]);
    }
}

// ---------------------------------------------------------------------------------------------
// oughta init

// ---------------------------------------------------------------------------------------------
// What the pages teach

// ---------------------------------------------------------------------------------------------
// Packaging
