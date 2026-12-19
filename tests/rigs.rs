//! The native tests that decide oughts' verdicts. Each rig's tests live in its folder, inside the
//! hashing boundary: `.oughta/rigs/NAME/test.rs` is module `NAME` here, so its tests run as
//! `cargo test --test rigs -- --exact NAME::TEST`. This file only wires them in: a rig whose
//! module is missing runs no test, which fails it.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/mod.rs"]
mod helpers;

// Rigs, by name.
#[path = "../.oughta/rigs/docs_examples_run/test.rs"]
mod docs_examples_run;
#[path = "../.oughta/rigs/dot_oughta_gitignore_nested/test.rs"]
mod dot_oughta_gitignore_nested;
#[path = "../.oughta/rigs/g19_probe_output_not_in_git/test.rs"]
mod g19_probe_output_not_in_git;
#[path = "../.oughta/rigs/no_git_needed/test.rs"]
mod no_git_needed;
#[path = "../.oughta/rigs/output_snapshots_pinned/test.rs"]
mod output_snapshots_pinned;
#[path = "../.oughta/rigs/project_root_found_walking_up/test.rs"]
mod project_root_found_walking_up;
#[path = "../.oughta/rigs/state_stays_in_the_rig_folder/test.rs"]
mod state_stays_in_the_rig_folder;
