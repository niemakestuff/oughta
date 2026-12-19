//! The native tests that decide oughts' verdicts. Each rig's tests live in its folder, inside the
//! hashing boundary: `.oughta/rigs/NAME/test.rs` is module `NAME` here, so its tests run as
//! `cargo test --test rigs -- --exact NAME::TEST`. This file only wires them in: a rig whose
//! module is missing runs no test, which fails it.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/mod.rs"]
mod helpers;

// Rigs, by name.
#[path = "../.oughta/rigs/agent_feedback_form_requires_the_draft_fields/test.rs"]
mod agent_feedback_form_requires_the_draft_fields;
#[path = "../.oughta/rigs/agent_feedback_form_title_and_label/test.rs"]
mod agent_feedback_form_title_and_label;
#[path = "../.oughta/rigs/agents_md_section/test.rs"]
mod agents_md_section;
#[path = "../.oughta/rigs/agents_reminded_to_leave_feedback/test.rs"]
mod agents_reminded_to_leave_feedback;
#[path = "../.oughta/rigs/audit_booleans_are_strict/test.rs"]
mod audit_booleans_are_strict;
#[path = "../.oughta/rigs/audit_e0601_names_file_line_and_field/test.rs"]
mod audit_e0601_names_file_line_and_field;
#[path = "../.oughta/rigs/audit_e0603_started_at_matches_the_name/test.rs"]
mod audit_e0603_started_at_matches_the_name;
#[path = "../.oughta/rigs/audit_e0604_times_are_timestamps/test.rs"]
mod audit_e0604_times_are_timestamps;
#[path = "../.oughta/rigs/audit_e0605_unfinished_reason_iff_unfinished/test.rs"]
mod audit_e0605_unfinished_reason_iff_unfinished;
#[path = "../.oughta/rigs/audit_e0607_earlier_points_at_a_finding/test.rs"]
mod audit_e0607_earlier_points_at_a_finding;
#[path = "../.oughta/rigs/audit_e0608_finding_ids_unique_per_log/test.rs"]
mod audit_e0608_finding_ids_unique_per_log;
#[path = "../.oughta/rigs/audit_environment_has_three_fields/test.rs"]
mod audit_environment_has_three_fields;
#[path = "../.oughta/rigs/audit_examples_in_docs_are_valid/test.rs"]
mod audit_examples_in_docs_are_valid;
#[path = "../.oughta/rigs/audit_finding_ids_whole_numbers/test.rs"]
mod audit_finding_ids_whole_numbers;
#[path = "../.oughta/rigs/audit_first_invalid_log_by_name/test.rs"]
mod audit_first_invalid_log_by_name;
#[path = "../.oughta/rigs/audit_kinds_and_statuses_exact/test.rs"]
mod audit_kinds_and_statuses_exact;
#[path = "../.oughta/rigs/audit_logs_are_yaml_files_in_audits/test.rs"]
mod audit_logs_are_yaml_files_in_audits;
#[path = "../.oughta/rigs/audit_nested_fields_exact/test.rs"]
mod audit_nested_fields_exact;
#[path = "../.oughta/rigs/audit_optional_fields_and_nullable_commit/test.rs"]
mod audit_optional_fields_and_nullable_commit;
#[path = "../.oughta/rigs/ci_matrix_never_cancels/test.rs"]
mod ci_matrix_never_cancels;
#[path = "../.oughta/rigs/ci_reuses_builds/test.rs"]
mod ci_reuses_builds;
#[path = "../.oughta/rigs/ci_uses_the_pinned_toolchain/test.rs"]
mod ci_uses_the_pinned_toolchain;
#[path = "../.oughta/rigs/commands_exactly_seven/test.rs"]
mod commands_exactly_seven;
#[path = "../.oughta/rigs/commands_listed_in_workflow_order/test.rs"]
mod commands_listed_in_workflow_order;
#[path = "../.oughta/rigs/cookbook_pages_show_their_projects_files/test.rs"]
mod cookbook_pages_show_their_projects_files;
#[path = "../.oughta/rigs/crate_package_leaves_out_project_files/test.rs"]
mod crate_package_leaves_out_project_files;
#[path = "../.oughta/rigs/design_notes_open_with_their_decision/test.rs"]
mod design_notes_open_with_their_decision;
#[path = "../.oughta/rigs/dev_builds_keep_only_line_tables/test.rs"]
mod dev_builds_keep_only_line_tables;
#[path = "../.oughta/rigs/dist_builds_with_the_release_profile/test.rs"]
mod dist_builds_with_the_release_profile;
#[path = "../.oughta/rigs/dist_installs_into_cargo_home/test.rs"]
mod dist_installs_into_cargo_home;
#[path = "../.oughta/rigs/docs_changes_rebuild_the_binary/test.rs"]
mod docs_changes_rebuild_the_binary;
#[path = "../.oughta/rigs/docs_examples_run/test.rs"]
mod docs_examples_run;
#[path = "../.oughta/rigs/docs_planned_structure/test.rs"]
mod docs_planned_structure;
#[path = "../.oughta/rigs/docs_printed_verbatim/test.rs"]
mod docs_printed_verbatim;
#[path = "../.oughta/rigs/docs_use_no_selling_words/test.rs"]
mod docs_use_no_selling_words;
#[path = "../.oughta/rigs/dot_oughta_gitignore_nested/test.rs"]
mod dot_oughta_gitignore_nested;
#[path = "../.oughta/rigs/drift_flag_repeats_add_up/test.rs"]
mod drift_flag_repeats_add_up;
#[path = "../.oughta/rigs/dual_licensed_everywhere/test.rs"]
mod dual_licensed_everywhere;
#[path = "../.oughta/rigs/errors_print_on_standard_error/test.rs"]
mod errors_print_on_standard_error;
#[path = "../.oughta/rigs/errors_start_with_their_code/test.rs"]
mod errors_start_with_their_code;
#[path = "../.oughta/rigs/every_package_is_dual_licensed/test.rs"]
mod every_package_is_dual_licensed;
#[path = "../.oughta/rigs/flag_help_shows_values_and_defaults/test.rs"]
mod flag_help_shows_values_and_defaults;
#[path = "../.oughta/rigs/g19_probe_output_not_in_git/test.rs"]
mod g19_probe_output_not_in_git;
#[path = "../.oughta/rigs/github_release_uploads_only_files/test.rs"]
mod github_release_uploads_only_files;
#[path = "../.oughta/rigs/glossary_defines_exactly_the_terms/test.rs"]
mod glossary_defines_exactly_the_terms;
#[path = "../.oughta/rigs/help_agents_invites_feedback/test.rs"]
mod help_agents_invites_feedback;
#[path = "../.oughta/rigs/help_agents_is_the_entry_point/test.rs"]
mod help_agents_is_the_entry_point;
#[path = "../.oughta/rigs/help_agents_makes_the_spec_the_source_of_truth/test.rs"]
mod help_agents_makes_the_spec_the_source_of_truth;
#[path = "../.oughta/rigs/help_agents_points_at_glossary_and_cookbook/test.rs"]
mod help_agents_points_at_glossary_and_cookbook;
#[path = "../.oughta/rigs/help_agents_says_what_done_means/test.rs"]
mod help_agents_says_what_done_means;
#[path = "../.oughta/rigs/help_agents_teaches_recording_decisions/test.rs"]
mod help_agents_teaches_recording_decisions;
#[path = "../.oughta/rigs/help_audit_teaches_the_procedure/test.rs"]
mod help_audit_teaches_the_procedure;
#[path = "../.oughta/rigs/help_command_prints_its_cli_help/test.rs"]
mod help_command_prints_its_cli_help;
#[path = "../.oughta/rigs/help_error_codes_in_any_case/test.rs"]
mod help_error_codes_in_any_case;
#[path = "../.oughta/rigs/help_feedback_teaches_reporting/test.rs"]
mod help_feedback_teaches_reporting;
#[path = "../.oughta/rigs/help_index_lists_commands_topics_and_codes/test.rs"]
mod help_index_lists_commands_topics_and_codes;
#[path = "../.oughta/rigs/help_mentions_only_real_flags/test.rs"]
mod help_mentions_only_real_flags;
#[path = "../.oughta/rigs/help_migrate_teaches_the_steps/test.rs"]
mod help_migrate_teaches_the_steps;
#[path = "../.oughta/rigs/help_migrate_teaches_writing_and_done/test.rs"]
mod help_migrate_teaches_writing_and_done;
#[path = "../.oughta/rigs/help_needs_no_project/test.rs"]
mod help_needs_no_project;
#[path = "../.oughta/rigs/help_references_resolve/test.rs"]
mod help_references_resolve;
#[path = "../.oughta/rigs/help_rig_teaches_the_cycle/test.rs"]
mod help_rig_teaches_the_cycle;
#[path = "../.oughta/rigs/help_spec_teaches_writing_oughts/test.rs"]
mod help_spec_teaches_writing_oughts;
#[path = "../.oughta/rigs/help_topics_for_agents/test.rs"]
mod help_topics_for_agents;
#[path = "../.oughta/rigs/help_triage_explains_what_isnt_a_verdict/test.rs"]
mod help_triage_explains_what_isnt_a_verdict;
#[path = "../.oughta/rigs/help_triage_lists_error_causes/test.rs"]
mod help_triage_lists_error_causes;
#[path = "../.oughta/rigs/help_triage_teaches_investigation/test.rs"]
mod help_triage_teaches_investigation;
#[path = "../.oughta/rigs/init_agent_files_hint_wording/test.rs"]
mod init_agent_files_hint_wording;
#[path = "../.oughta/rigs/init_appends_missing_gitignore_lines/test.rs"]
mod init_appends_missing_gitignore_lines;
#[path = "../.oughta/rigs/init_creates_folders_before_checking_the_lock/test.rs"]
mod init_creates_folders_before_checking_the_lock;
#[path = "../.oughta/rigs/init_e0801_names_the_outer_project/test.rs"]
mod init_e0801_names_the_outer_project;
#[path = "../.oughta/rigs/init_e0802_on_unmatched_markers/test.rs"]
mod init_e0802_on_unmatched_markers;
#[path = "../.oughta/rigs/init_empty_agents_md_gets_only_the_section/test.rs"]
mod init_empty_agents_md_gets_only_the_section;
#[path = "../.oughta/rigs/init_new_project_refuses_unmatched_markers/test.rs"]
mod init_new_project_refuses_unmatched_markers;
#[path = "../.oughta/rigs/init_offers_migration_when_spec_empty/test.rs"]
mod init_offers_migration_when_spec_empty;
#[path = "../.oughta/rigs/init_prints_one_line_per_change/test.rs"]
mod init_prints_one_line_per_change;
#[path = "../.oughta/rigs/init_unmatched_markers_refused_only_when_writing/test.rs"]
mod init_unmatched_markers_refused_only_when_writing;
#[path = "../.oughta/rigs/init_works_with_a_broken_spec/test.rs"]
mod init_works_with_a_broken_spec;
#[path = "../.oughta/rigs/json_errors_go_to_stdout/test.rs"]
mod json_errors_go_to_stdout;
#[path = "../.oughta/rigs/no_command_prints_the_help/test.rs"]
mod no_command_prints_the_help;
#[path = "../.oughta/rigs/no_git_needed/test.rs"]
mod no_git_needed;
#[path = "../.oughta/rigs/not_run_output_says_how_to_run_it/test.rs"]
mod not_run_output_says_how_to_run_it;
#[path = "../.oughta/rigs/npm_launcher_explains_failures/test.rs"]
mod npm_launcher_explains_failures;
#[path = "../.oughta/rigs/npm_launcher_passes_on_signals/test.rs"]
mod npm_launcher_passes_on_signals;
#[path = "../.oughta/rigs/npm_package_ships_four_files/test.rs"]
mod npm_package_ships_four_files;
#[path = "../.oughta/rigs/npm_platform_packages_match_one_system/test.rs"]
mod npm_platform_packages_match_one_system;
#[path = "../.oughta/rigs/npm_smoke_installs_the_runners_platform_package/test.rs"]
mod npm_smoke_installs_the_runners_platform_package;
#[path = "../.oughta/rigs/output_snapshots_pinned/test.rs"]
mod output_snapshots_pinned;
#[path = "../.oughta/rigs/package_metadata_uses_project_wording/test.rs"]
mod package_metadata_uses_project_wording;
#[path = "../.oughta/rigs/packages_name_the_repository/test.rs"]
mod packages_name_the_repository;
#[path = "../.oughta/rigs/principles_note_lists_principles_and_non_goals/test.rs"]
mod principles_note_lists_principles_and_non_goals;
#[path = "../.oughta/rigs/project_root_found_walking_up/test.rs"]
mod project_root_found_walking_up;
#[path = "../.oughta/rigs/readme_install_lists_every_channel/test.rs"]
mod readme_install_lists_every_channel;
#[path = "../.oughta/rigs/readme_opens_with_project_wording/test.rs"]
mod readme_opens_with_project_wording;
#[path = "../.oughta/rigs/readme_quickstart_steps/test.rs"]
mod readme_quickstart_steps;
#[path = "../.oughta/rigs/release_builds_are_optimized/test.rs"]
mod release_builds_are_optimized;
#[path = "../.oughta/rigs/release_pins_cargo_dist/test.rs"]
mod release_pins_cargo_dist;
#[path = "../.oughta/rigs/release_plz_runs_one_at_a_time/test.rs"]
mod release_plz_runs_one_at_a_time;
#[path = "../.oughta/rigs/release_runs_on_version_tags/test.rs"]
mod release_runs_on_version_tags;
#[path = "../.oughta/rigs/state_stays_in_the_rig_folder/test.rs"]
mod state_stays_in_the_rig_folder;
#[path = "../.oughta/rigs/version_on_every_command/test.rs"]
mod version_on_every_command;
#[path = "../.oughta/rigs/workflows_use_no_retired_runners/test.rs"]
mod workflows_use_no_retired_runners;
#[path = "../.oughta/rigs/working_with_agents_guide_covers_roles/test.rs"]
mod working_with_agents_guide_covers_roles;
