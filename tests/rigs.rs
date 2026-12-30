//! The native tests that decide oughts' verdicts. Each rig's tests live in its folder, inside the
//! hashing boundary: `.oughta/rigs/NAME/test.rs` is module `NAME` here, so its tests run as
//! `cargo test --test rigs -- --exact NAME::TEST`. This file only wires them in: a rig whose
//! module is missing runs no test, which fails it.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/mod.rs"]
mod helpers;
#[path = "../.oughta/shared/rust/naming.rs"]
mod naming;

// Rigs, by name.
#[path = "../.oughta/rigs/a_crashed_run_leaves_no_guard_held/test.rs"]
mod a_crashed_run_leaves_no_guard_held;
#[path = "../.oughta/rigs/abstract_oughts_have_no_drift/test.rs"]
mod abstract_oughts_have_no_drift;
#[path = "../.oughta/rigs/abstract_verdict_order/test.rs"]
mod abstract_verdict_order;
#[path = "../.oughta/rigs/agent_feedback_form_requires_the_draft_fields/test.rs"]
mod agent_feedback_form_requires_the_draft_fields;
#[path = "../.oughta/rigs/agent_feedback_form_title_and_label/test.rs"]
mod agent_feedback_form_title_and_label;
#[path = "../.oughta/rigs/agent_files_standard_paths/test.rs"]
mod agent_files_standard_paths;
#[path = "../.oughta/rigs/agents_md_compares_with_todays_use/test.rs"]
mod agents_md_compares_with_todays_use;
#[path = "../.oughta/rigs/agents_md_keeps_session_tasks/test.rs"]
mod agents_md_keeps_session_tasks;
#[path = "../.oughta/rigs/agents_md_reads_what_it_is_offered/test.rs"]
mod agents_md_reads_what_it_is_offered;
#[path = "../.oughta/rigs/agents_md_section/test.rs"]
mod agents_md_section;
#[path = "../.oughta/rigs/agents_md_states_commit_style/test.rs"]
mod agents_md_states_commit_style;
#[path = "../.oughta/rigs/agents_read_oughts_with_the_build_under_test/test.rs"]
mod agents_read_oughts_with_the_build_under_test;
#[path = "../.oughta/rigs/agents_reminded_to_leave_feedback/test.rs"]
mod agents_reminded_to_leave_feedback;
#[path = "../.oughta/rigs/api_changes_designed_in_an_ought_first/test.rs"]
mod api_changes_designed_in_an_ought_first;
#[path = "../.oughta/rigs/api_mistakes_caught_by_types/test.rs"]
mod api_mistakes_caught_by_types;
#[path = "../.oughta/rigs/audit_booleans_are_strict/test.rs"]
mod audit_booleans_are_strict;
#[path = "../.oughta/rigs/audit_checks_in_a_fixed_order/test.rs"]
mod audit_checks_in_a_fixed_order;
#[path = "../.oughta/rigs/audit_e0601_names_file_line_and_field/test.rs"]
mod audit_e0601_names_file_line_and_field;
#[path = "../.oughta/rigs/audit_e0601_not_utf8/test.rs"]
mod audit_e0601_not_utf8;
#[path = "../.oughta/rigs/audit_e0602_file_name_is_the_id/test.rs"]
mod audit_e0602_file_name_is_the_id;
#[path = "../.oughta/rigs/audit_e0603_started_at_matches_the_name/test.rs"]
mod audit_e0603_started_at_matches_the_name;
#[path = "../.oughta/rigs/audit_e0604_times_are_timestamps/test.rs"]
mod audit_e0604_times_are_timestamps;
#[path = "../.oughta/rigs/audit_e0605_unfinished_reason_iff_unfinished/test.rs"]
mod audit_e0605_unfinished_reason_iff_unfinished;
#[path = "../.oughta/rigs/audit_e0606_earlier_matches_status/test.rs"]
mod audit_e0606_earlier_matches_status;
#[path = "../.oughta/rigs/audit_e0607_earlier_points_at_a_finding/test.rs"]
mod audit_e0607_earlier_points_at_a_finding;
#[path = "../.oughta/rigs/audit_e0608_finding_ids_unique_per_log/test.rs"]
mod audit_e0608_finding_ids_unique_per_log;
#[path = "../.oughta/rigs/audit_e0610_format_version/test.rs"]
mod audit_e0610_format_version;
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
#[path = "../.oughta/rigs/audit_log_format/test.rs"]
mod audit_log_format;
#[path = "../.oughta/rigs/audit_logs_and_state_not_in_rig_hash/test.rs"]
mod audit_logs_and_state_not_in_rig_hash;
#[path = "../.oughta/rigs/audit_logs_are_yaml_files_in_audits/test.rs"]
mod audit_logs_are_yaml_files_in_audits;
#[path = "../.oughta/rigs/audit_logs_stay_valid/test.rs"]
mod audit_logs_stay_valid;
#[path = "../.oughta/rigs/audit_logs_validated_on_load/test.rs"]
mod audit_logs_validated_on_load;
#[path = "../.oughta/rigs/audit_nested_fields_exact/test.rs"]
mod audit_nested_fields_exact;
#[path = "../.oughta/rigs/audit_optional_fields_and_nullable_commit/test.rs"]
mod audit_optional_fields_and_nullable_commit;
#[path = "../.oughta/rigs/benchmark_kept_as_a_skill/test.rs"]
mod benchmark_kept_as_a_skill;
#[path = "../.oughta/rigs/benchmark_names_no_ones_machine/test.rs"]
mod benchmark_names_no_ones_machine;
#[path = "../.oughta/rigs/boundary_change_reason/test.rs"]
mod boundary_change_reason;
#[path = "../.oughta/rigs/boundary_hashed_before_drift/test.rs"]
mod boundary_hashed_before_drift;
#[path = "../.oughta/rigs/broken_lists_every_invalid_rig/test.rs"]
mod broken_lists_every_invalid_rig;
#[path = "../.oughta/rigs/broken_reason_for_a_missing_rig_folder/test.rs"]
mod broken_reason_for_a_missing_rig_folder;
#[path = "../.oughta/rigs/broken_reason_for_a_symlink/test.rs"]
mod broken_reason_for_a_symlink;
#[path = "../.oughta/rigs/build_errors_say_the_fix/test.rs"]
mod build_errors_say_the_fix;
#[path = "../.oughta/rigs/busy_hint_waits_for_the_other_run/test.rs"]
mod busy_hint_waits_for_the_other_run;
#[path = "../.oughta/rigs/busy_machine_never_makes_a_cue_slow/test.rs"]
mod busy_machine_never_makes_a_cue_slow;
#[path = "../.oughta/rigs/busy_ought_shows_its_last_verdict/test.rs"]
mod busy_ought_shows_its_last_verdict;
#[path = "../.oughta/rigs/capped_output_says_what_was_dropped/test.rs"]
mod capped_output_says_what_was_dropped;
#[path = "../.oughta/rigs/cargo_lock_committed/test.rs"]
mod cargo_lock_committed;
#[path = "../.oughta/rigs/ci_matrix_never_cancels/test.rs"]
mod ci_matrix_never_cancels;
#[path = "../.oughta/rigs/ci_reads_oughts_with_the_build_under_test/test.rs"]
mod ci_reads_oughts_with_the_build_under_test;
#[path = "../.oughta/rigs/ci_reuses_builds/test.rs"]
mod ci_reuses_builds;
#[path = "../.oughta/rigs/ci_runs_every_check/test.rs"]
mod ci_runs_every_check;
#[path = "../.oughta/rigs/ci_uses_the_pinned_toolchain/test.rs"]
mod ci_uses_the_pinned_toolchain;
#[path = "../.oughta/rigs/ci_version_warning_says_the_fix/test.rs"]
mod ci_version_warning_says_the_fix;
#[path = "../.oughta/rigs/closed_output_ends_quietly/test.rs"]
mod closed_output_ends_quietly;
#[path = "../.oughta/rigs/colors_only_for_terminals/test.rs"]
mod colors_only_for_terminals;
#[path = "../.oughta/rigs/command_errors_are_values/test.rs"]
mod command_errors_are_values;
#[path = "../.oughta/rigs/command_one_line_descriptions/test.rs"]
mod command_one_line_descriptions;
#[path = "../.oughta/rigs/command_output_stays_in_rig/test.rs"]
mod command_output_stays_in_rig;
#[path = "../.oughta/rigs/commands_exactly_seven/test.rs"]
mod commands_exactly_seven;
#[path = "../.oughta/rigs/commands_found_through_path/test.rs"]
mod commands_found_through_path;
#[path = "../.oughta/rigs/commands_in_project_root_stdin_closed/test.rs"]
mod commands_in_project_root_stdin_closed;
#[path = "../.oughta/rigs/commands_listed_in_workflow_order/test.rs"]
mod commands_listed_in_workflow_order;
#[path = "../.oughta/rigs/commands_warn_when_ci_runs_another_version/test.rs"]
mod commands_warn_when_ci_runs_another_version;
#[path = "../.oughta/rigs/concrete_has_checked_abstract_has_children/test.rs"]
mod concrete_has_checked_abstract_has_children;
#[path = "../.oughta/rigs/context_has_exactly_its_members/test.rs"]
mod context_has_exactly_its_members;
#[path = "../.oughta/rigs/contexts_per_role/test.rs"]
mod contexts_per_role;
#[path = "../.oughta/rigs/contract_states_hashing_boundary/test.rs"]
mod contract_states_hashing_boundary;
#[path = "../.oughta/rigs/cookbook_pages_show_their_projects_files/test.rs"]
mod cookbook_pages_show_their_projects_files;
#[path = "../.oughta/rigs/cookbook_real_probes_fail_on_a_broken_subject/test.rs"]
mod cookbook_real_probes_fail_on_a_broken_subject;
#[path = "../.oughta/rigs/cookbook_real_probes_pass/test.rs"]
mod cookbook_real_probes_pass;
#[path = "../.oughta/rigs/cookbook_recipes_run/test.rs"]
mod cookbook_recipes_run;
#[path = "../.oughta/rigs/crate_package_leaves_out_project_files/test.rs"]
mod crate_package_leaves_out_project_files;
#[path = "../.oughta/rigs/created_context_drift_worked_out_once/test.rs"]
mod created_context_drift_worked_out_once;
#[path = "../.oughta/rigs/created_context_sees_the_run_start/test.rs"]
mod created_context_sees_the_run_start;
#[path = "../.oughta/rigs/csv_decode_available/test.rs"]
mod csv_decode_available;
#[path = "../.oughta/rigs/ctx_member_arguments_checked/test.rs"]
mod ctx_member_arguments_checked;
#[path = "../.oughta/rigs/cue_and_probe_share_the_store/test.rs"]
mod cue_and_probe_share_the_store;
#[path = "../.oughta/rigs/cue_and_probe_timed_separately/test.rs"]
mod cue_and_probe_timed_separately;
#[path = "../.oughta/rigs/cue_answers_with_bool/test.rs"]
mod cue_answers_with_bool;
#[path = "../.oughta/rigs/cue_error_has_no_probe_time/test.rs"]
mod cue_error_has_no_probe_time;
#[path = "../.oughta/rigs/cue_error_is_error_reading/test.rs"]
mod cue_error_is_error_reading;
#[path = "../.oughta/rigs/cue_required_unless_always/test.rs"]
mod cue_required_unless_always;
#[path = "../.oughta/rigs/cue_skip_counts_for_boundary_changes/test.rs"]
mod cue_skip_counts_for_boundary_changes;
#[path = "../.oughta/rigs/current_time_follows_tz/test.rs"]
mod current_time_follows_tz;
#[path = "../.oughta/rigs/current_time_is_local/test.rs"]
mod current_time_is_local;
#[path = "../.oughta/rigs/dangling_links_that_hold_no_oughts_ignored/test.rs"]
mod dangling_links_that_hold_no_oughts_ignored;
#[path = "../.oughta/rigs/dangling_lock_link_refused/test.rs"]
mod dangling_lock_link_refused;
#[path = "../.oughta/rigs/dangling_oughts_link_refused/test.rs"]
mod dangling_oughts_link_refused;
#[path = "../.oughta/rigs/deliberately_unused_crates_stay_out/test.rs"]
mod deliberately_unused_crates_stay_out;
#[path = "../.oughta/rigs/deny_policy/test.rs"]
mod deny_policy;
#[path = "../.oughta/rigs/dependencies_are_the_chosen_crates/test.rs"]
mod dependencies_are_the_chosen_crates;
#[path = "../.oughta/rigs/derived_verdict_wip_when_nothing_counts/test.rs"]
mod derived_verdict_wip_when_nothing_counts;
#[path = "../.oughta/rigs/design_notes_open_with_their_decision/test.rs"]
mod design_notes_open_with_their_decision;
#[path = "../.oughta/rigs/dev_builds_keep_only_line_tables/test.rs"]
mod dev_builds_keep_only_line_tables;
#[path = "../.oughta/rigs/directory_link_is_broken/test.rs"]
mod directory_link_is_broken;
#[path = "../.oughta/rigs/dist_builds_six_targets/test.rs"]
mod dist_builds_six_targets;
#[path = "../.oughta/rigs/dist_builds_with_the_release_profile/test.rs"]
mod dist_builds_with_the_release_profile;
#[path = "../.oughta/rigs/dist_installs_into_cargo_home/test.rs"]
mod dist_installs_into_cargo_home;
#[path = "../.oughta/rigs/docs_call_the_field_checked/test.rs"]
mod docs_call_the_field_checked;
#[path = "../.oughta/rigs/docs_changes_rebuild_the_binary/test.rs"]
mod docs_changes_rebuild_the_binary;
#[path = "../.oughta/rigs/docs_examples_run/test.rs"]
mod docs_examples_run;
#[path = "../.oughta/rigs/docs_only_in_docs_folder/test.rs"]
mod docs_only_in_docs_folder;
#[path = "../.oughta/rigs/docs_planned_structure/test.rs"]
mod docs_planned_structure;
#[path = "../.oughta/rigs/docs_show_goals_outside_software/test.rs"]
mod docs_show_goals_outside_software;
#[path = "../.oughta/rigs/docs_show_the_reference_example/test.rs"]
mod docs_show_the_reference_example;
#[path = "../.oughta/rigs/docs_use_no_selling_words/test.rs"]
mod docs_use_no_selling_words;
#[path = "../.oughta/rigs/dot_oughta_gitignore_nested/test.rs"]
mod dot_oughta_gitignore_nested;
#[path = "../.oughta/rigs/dot_yaml_file_name/test.rs"]
mod dot_yaml_file_name;
#[path = "../.oughta/rigs/drift_codes_in_run_json/test.rs"]
mod drift_codes_in_run_json;
#[path = "../.oughta/rigs/drift_flag_reads_only_runnable_statuses/test.rs"]
mod drift_flag_reads_only_runnable_statuses;
#[path = "../.oughta/rigs/drift_flag_repeats_add_up/test.rs"]
mod drift_flag_repeats_add_up;
#[path = "../.oughta/rigs/drift_lists_comma_separated_any_case/test.rs"]
mod drift_lists_comma_separated_any_case;
#[path = "../.oughta/rigs/drift_precedence/test.rs"]
mod drift_precedence;
#[path = "../.oughta/rigs/drift_reading_counts_once_locked/test.rs"]
mod drift_reading_counts_once_locked;
#[path = "../.oughta/rigs/drifted_reading_says_its_drift/test.rs"]
mod drifted_reading_says_its_drift;
#[path = "../.oughta/rigs/drill_anyway_hint/test.rs"]
mod drill_anyway_hint;
#[path = "../.oughta/rigs/drill_case_expects_reason_text/test.rs"]
mod drill_case_expects_reason_text;
#[path = "../.oughta/rigs/drill_case_wording/test.rs"]
mod drill_case_wording;
#[path = "../.oughta/rigs/drill_cases_checked_at_load/test.rs"]
mod drill_cases_checked_at_load;
#[path = "../.oughta/rigs/drill_fallback_is_a_real_reading/test.rs"]
mod drill_fallback_is_a_real_reading;
#[path = "../.oughta/rigs/drill_fallback_keeps_the_probe_timeout/test.rs"]
mod drill_fallback_keeps_the_probe_timeout;
#[path = "../.oughta/rigs/drill_fallback_keeps_the_store/test.rs"]
mod drill_fallback_keeps_the_store;
#[path = "../.oughta/rigs/drill_has_a_fixed_five_second_limit/test.rs"]
mod drill_has_a_fixed_five_second_limit;
#[path = "../.oughta/rigs/drill_json_rows/test.rs"]
mod drill_json_rows;
#[path = "../.oughta/rigs/drill_json_rows_without_a_drill_field/test.rs"]
mod drill_json_rows_without_a_drill_field;
#[path = "../.oughta/rigs/drill_never_runs_cues/test.rs"]
mod drill_never_runs_cues;
#[path = "../.oughta/rigs/drill_param_missing_wording/test.rs"]
mod drill_param_missing_wording;
#[path = "../.oughta/rigs/drill_probe_call_always_checked/test.rs"]
mod drill_probe_call_always_checked;
#[path = "../.oughta/rigs/drill_probes_ignore_busy_oughts/test.rs"]
mod drill_probes_ignore_busy_oughts;
#[path = "../.oughta/rigs/drill_probes_see_no_state/test.rs"]
mod drill_probes_see_no_state;
#[path = "../.oughta/rigs/drill_reports_mismatched_cases/test.rs"]
mod drill_reports_mismatched_cases;
#[path = "../.oughta/rigs/drill_runs_each_case/test.rs"]
mod drill_runs_each_case;
#[path = "../.oughta/rigs/dual_licensed_everywhere/test.rs"]
mod dual_licensed_everywhere;
#[path = "../.oughta/rigs/duplicate_names_rejected/test.rs"]
mod duplicate_names_rejected;
#[path = "../.oughta/rigs/e0201_missing_says_whether_a_rig_exists/test.rs"]
mod e0201_missing_says_whether_a_rig_exists;
#[path = "../.oughta/rigs/e0202_wip_still_locked_message/test.rs"]
mod e0202_wip_still_locked_message;
#[path = "../.oughta/rigs/e0203_stale_says_what_to_rebuild/test.rs"]
mod e0203_stale_says_what_to_rebuild;
#[path = "../.oughta/rigs/e0204_modified_message/test.rs"]
mod e0204_modified_message;
#[path = "../.oughta/rigs/e0205_broken_message_gives_the_reason/test.rs"]
mod e0205_broken_message_gives_the_reason;
#[path = "../.oughta/rigs/e0206_orphan_message/test.rs"]
mod e0206_orphan_message;
#[path = "../.oughta/rigs/e0306_wording/test.rs"]
mod e0306_wording;
#[path = "../.oughta/rigs/e0308_wording/test.rs"]
mod e0308_wording;
#[path = "../.oughta/rigs/e0310_wording/test.rs"]
mod e0310_wording;
#[path = "../.oughta/rigs/e0701_lock_refused_while_runs_hold_the_run_guard/test.rs"]
mod e0701_lock_refused_while_runs_hold_the_run_guard;
#[path = "../.oughta/rigs/e0702_state_must_be_ignored/test.rs"]
mod e0702_state_must_be_ignored;
#[path = "../.oughta/rigs/e0703_lock_interrupted_writes_nothing/test.rs"]
mod e0703_lock_interrupted_writes_nothing;
#[path = "../.oughta/rigs/empty_directories_not_hashed/test.rs"]
mod empty_directories_not_hashed;
#[path = "../.oughta/rigs/empty_env_var_passed/test.rs"]
mod empty_env_var_passed;
#[path = "../.oughta/rigs/entries_in_byte_order/test.rs"]
mod entries_in_byte_order;
#[path = "../.oughta/rigs/env_names_case_insensitive_on_windows/test.rs"]
mod env_names_case_insensitive_on_windows;
#[path = "../.oughta/rigs/error_only_from_failures/test.rs"]
mod error_only_from_failures;
#[path = "../.oughta/rigs/error_pages_titled_with_their_code/test.rs"]
mod error_pages_titled_with_their_code;
#[path = "../.oughta/rigs/error_reasons_in_parentheses/test.rs"]
mod error_reasons_in_parentheses;
#[path = "../.oughta/rigs/errors_exit_2/test.rs"]
mod errors_exit_2;
#[path = "../.oughta/rigs/errors_print_on_standard_error/test.rs"]
mod errors_print_on_standard_error;
#[path = "../.oughta/rigs/errors_start_with_their_code/test.rs"]
mod errors_start_with_their_code;
#[path = "../.oughta/rigs/every_guarantee_has_a_native_test/test.rs"]
mod every_guarantee_has_a_native_test;
#[path = "../.oughta/rigs/every_native_test_backs_an_ought/test.rs"]
mod every_native_test_backs_an_ought;
#[path = "../.oughta/rigs/every_package_is_dual_licensed/test.rs"]
mod every_package_is_dual_licensed;
#[path = "../.oughta/rigs/example_cues_behave/test.rs"]
mod example_cues_behave;
#[path = "../.oughta/rigs/fail_and_unknown_reasons_shown_as_given/test.rs"]
mod fail_and_unknown_reasons_shown_as_given;
#[path = "../.oughta/rigs/failed_rename_leaves_no_temporary_file/test.rs"]
mod failed_rename_leaves_no_temporary_file;
#[path = "../.oughta/rigs/failed_state_write_keeps_other_readings/test.rs"]
mod failed_state_write_keeps_other_readings;
#[path = "../.oughta/rigs/field_values_checked/test.rs"]
mod field_values_checked;
#[path = "../.oughta/rigs/file_errors_name_the_file/test.rs"]
mod file_errors_name_the_file;
#[path = "../.oughta/rigs/files_and_directories_are_oughts/test.rs"]
mod files_and_directories_are_oughts;
#[path = "../.oughta/rigs/fixed_time_limits/test.rs"]
mod fixed_time_limits;
#[path = "../.oughta/rigs/flag_help_shows_values_and_defaults/test.rs"]
mod flag_help_shows_values_and_defaults;
#[path = "../.oughta/rigs/forgotten_rename_keeps_the_orphan_folder/test.rs"]
mod forgotten_rename_keeps_the_orphan_folder;
#[path = "../.oughta/rigs/format_is_human_or_json/test.rs"]
mod format_is_human_or_json;
#[path = "../.oughta/rigs/function_shape_wording/test.rs"]
mod function_shape_wording;
#[path = "../.oughta/rigs/g01_failure_stays_visible/test.rs"]
mod g01_failure_stays_visible;
#[path = "../.oughta/rigs/g02_verdicts_come_from_completed_readings/test.rs"]
mod g02_verdicts_come_from_completed_readings;
#[path = "../.oughta/rigs/g03_order_independent_context/test.rs"]
mod g03_order_independent_context;
#[path = "../.oughta/rigs/g04_store_advances_only_when_it_should/test.rs"]
mod g04_store_advances_only_when_it_should;
#[path = "../.oughta/rigs/g05_readings_cant_change_the_boundary/test.rs"]
mod g05_readings_cant_change_the_boundary;
#[path = "../.oughta/rigs/g06_minimal_environment/test.rs"]
mod g06_minimal_environment;
#[path = "../.oughta/rigs/g07_no_processes_outlive_the_run/test.rs"]
mod g07_no_processes_outlive_the_run;
#[path = "../.oughta/rigs/g08_interrupt_writes_nothing/test.rs"]
mod g08_interrupt_writes_nothing;
#[path = "../.oughta/rigs/g09_bounded_resources/test.rs"]
mod g09_bounded_resources;
#[path = "../.oughta/rigs/g10_no_recursion_or_deadlock/test.rs"]
mod g10_no_recursion_or_deadlock;
#[path = "../.oughta/rigs/g11_no_back_door_into_the_boundary/test.rs"]
mod g11_no_back_door_into_the_boundary;
#[path = "../.oughta/rigs/g12_any_change_changes_the_hash/test.rs"]
mod g12_any_change_changes_the_hash;
#[path = "../.oughta/rigs/g14_damaged_or_older_lock_refused/test.rs"]
mod g14_damaged_or_older_lock_refused;
#[path = "../.oughta/rigs/g15_lock_written_deterministically/test.rs"]
mod g15_lock_written_deterministically;
#[path = "../.oughta/rigs/g16_hashing_identical_everywhere/test.rs"]
mod g16_hashing_identical_everywhere;
#[path = "../.oughta/rigs/g17_concurrent_runs_safe/test.rs"]
mod g17_concurrent_runs_safe;
#[path = "../.oughta/rigs/g18_corrupt_history_harmless/test.rs"]
mod g18_corrupt_history_harmless;
#[path = "../.oughta/rigs/g19_probe_output_not_in_git/test.rs"]
mod g19_probe_output_not_in_git;
#[path = "../.oughta/rigs/g20_exit_zero_means_verified/test.rs"]
mod g20_exit_zero_means_verified;
#[path = "../.oughta/rigs/g21_identical_rig_language_missing_command_loud/test.rs"]
mod g21_identical_rig_language_missing_command_loud;
#[path = "../.oughta/rigs/g22_abstract_never_looks_better/test.rs"]
mod g22_abstract_never_looks_better;
#[path = "../.oughta/rigs/g24_misuse_never_breaks_the_tool/test.rs"]
mod g24_misuse_never_breaks_the_tool;
#[path = "../.oughta/rigs/g25_drill_cases_gate_locking/test.rs"]
mod g25_drill_cases_gate_locking;
#[path = "../.oughta/rigs/g26_crash_reported_as_a_bug/test.rs"]
mod g26_crash_reported_as_a_bug;
#[path = "../.oughta/rigs/g27_links_checked_out_as_files_refused/test.rs"]
mod g27_links_checked_out_as_files_refused;
#[path = "../.oughta/rigs/g28_file_fingerprint_follows_every_change/test.rs"]
mod g28_file_fingerprint_follows_every_change;
#[path = "../.oughta/rigs/github_release_uploads_only_files/test.rs"]
mod github_release_uploads_only_files;
#[path = "../.oughta/rigs/gitignore_patterns_match_case_sensitively/test.rs"]
mod gitignore_patterns_match_case_sensitively;
#[path = "../.oughta/rigs/glossary_defines_exactly_the_terms/test.rs"]
mod glossary_defines_exactly_the_terms;
#[path = "../.oughta/rigs/glossary_terms_keep_their_meaning/test.rs"]
mod glossary_terms_keep_their_meaning;
#[path = "../.oughta/rigs/guarantee_ids_never_reused/test.rs"]
mod guarantee_ids_never_reused;
#[path = "../.oughta/rigs/guide_cues_and_probes_page/test.rs"]
mod guide_cues_and_probes_page;
#[path = "../.oughta/rigs/guide_drift_and_locking_page/test.rs"]
mod guide_drift_and_locking_page;
#[path = "../.oughta/rigs/guide_hashing_boundary_page/test.rs"]
mod guide_hashing_boundary_page;
#[path = "../.oughta/rigs/guide_meta_oughts_page/test.rs"]
mod guide_meta_oughts_page;
#[path = "../.oughta/rigs/guide_oughts_and_prose_page/test.rs"]
mod guide_oughts_and_prose_page;
#[path = "../.oughta/rigs/guide_rigs_and_shared_page/test.rs"]
mod guide_rigs_and_shared_page;
#[path = "../.oughta/rigs/guides_agents_through_docs_not_a_workflow/test.rs"]
mod guides_agents_through_docs_not_a_workflow;
#[path = "../.oughta/rigs/hash_files_fingerprints_contents/test.rs"]
mod hash_files_fingerprints_contents;
#[path = "../.oughta/rigs/hash_ignores_only_project_gitignores/test.rs"]
mod hash_ignores_only_project_gitignores;
#[path = "../.oughta/rigs/help_agents_checks_decisions_before_handing_over/test.rs"]
mod help_agents_checks_decisions_before_handing_over;
#[path = "../.oughta/rigs/help_agents_defers_to_the_projects_instructions_on_talking/test.rs"]
mod help_agents_defers_to_the_projects_instructions_on_talking;
#[path = "../.oughta/rigs/help_agents_finds_the_oughts_covering_a_file/test.rs"]
mod help_agents_finds_the_oughts_covering_a_file;
#[path = "../.oughta/rigs/help_agents_invites_feedback/test.rs"]
mod help_agents_invites_feedback;
#[path = "../.oughta/rigs/help_agents_is_the_entry_point/test.rs"]
mod help_agents_is_the_entry_point;
#[path = "../.oughta/rigs/help_agents_leaves_scheduling_to_the_human/test.rs"]
mod help_agents_leaves_scheduling_to_the_human;
#[path = "../.oughta/rigs/help_agents_makes_the_spec_the_source_of_truth/test.rs"]
mod help_agents_makes_the_spec_the_source_of_truth;
#[path = "../.oughta/rigs/help_agents_points_at_glossary_and_cookbook/test.rs"]
mod help_agents_points_at_glossary_and_cookbook;
#[path = "../.oughta/rigs/help_agents_runs_the_projects_oughta/test.rs"]
mod help_agents_runs_the_projects_oughta;
#[path = "../.oughta/rigs/help_agents_says_what_done_means/test.rs"]
mod help_agents_says_what_done_means;
#[path = "../.oughta/rigs/help_agents_says_when_to_tell_the_human_what_to_review/test.rs"]
mod help_agents_says_when_to_tell_the_human_what_to_review;
#[path = "../.oughta/rigs/help_agents_searches_the_docs_before_workarounds/test.rs"]
mod help_agents_searches_the_docs_before_workarounds;
#[path = "../.oughta/rigs/help_agents_teaches_dated_pauses/test.rs"]
mod help_agents_teaches_dated_pauses;
#[path = "../.oughta/rigs/help_agents_teaches_recording_decisions/test.rs"]
mod help_agents_teaches_recording_decisions;
#[path = "../.oughta/rigs/help_and_version_flags_work_everywhere/test.rs"]
mod help_and_version_flags_work_everywhere;
#[path = "../.oughta/rigs/help_audit_teaches_the_procedure/test.rs"]
mod help_audit_teaches_the_procedure;
#[path = "../.oughta/rigs/help_command_prints_its_cli_help/test.rs"]
mod help_command_prints_its_cli_help;
#[path = "../.oughta/rigs/help_contract_prints_the_whole_contract/test.rs"]
mod help_contract_prints_the_whole_contract;
#[path = "../.oughta/rigs/help_error_codes_in_any_case/test.rs"]
mod help_error_codes_in_any_case;
#[path = "../.oughta/rigs/help_feedback_checks_the_docs_first/test.rs"]
mod help_feedback_checks_the_docs_first;
#[path = "../.oughta/rigs/help_feedback_teaches_reporting/test.rs"]
mod help_feedback_teaches_reporting;
#[path = "../.oughta/rigs/help_index_lists_commands_topics_and_codes/test.rs"]
mod help_index_lists_commands_topics_and_codes;
#[path = "../.oughta/rigs/help_index_sends_agents_to_help_agents/test.rs"]
mod help_index_sends_agents_to_help_agents;
#[path = "../.oughta/rigs/help_mentions_only_real_flags/test.rs"]
mod help_mentions_only_real_flags;
#[path = "../.oughta/rigs/help_migrate_checks_the_file_itself/test.rs"]
mod help_migrate_checks_the_file_itself;
#[path = "../.oughta/rigs/help_migrate_reads_moved_tests_against_intent/test.rs"]
mod help_migrate_reads_moved_tests_against_intent;
#[path = "../.oughta/rigs/help_migrate_teaches_the_steps/test.rs"]
mod help_migrate_teaches_the_steps;
#[path = "../.oughta/rigs/help_migrate_teaches_writing_and_done/test.rs"]
mod help_migrate_teaches_writing_and_done;
#[path = "../.oughta/rigs/help_needs_no_project/test.rs"]
mod help_needs_no_project;
#[path = "../.oughta/rigs/help_pages_printed_verbatim/test.rs"]
mod help_pages_printed_verbatim;
#[path = "../.oughta/rigs/help_references_resolve/test.rs"]
mod help_references_resolve;
#[path = "../.oughta/rigs/help_rig_teaches_the_cycle/test.rs"]
mod help_rig_teaches_the_cycle;
#[path = "../.oughta/rigs/help_search_lists_matching_lines/test.rs"]
mod help_search_lists_matching_lines;
#[path = "../.oughta/rigs/help_spec_teaches_checkable_intents/test.rs"]
mod help_spec_teaches_checkable_intents;
#[path = "../.oughta/rigs/help_spec_teaches_writing_oughts/test.rs"]
mod help_spec_teaches_writing_oughts;
#[path = "../.oughta/rigs/help_topics_for_agents/test.rs"]
mod help_topics_for_agents;
#[path = "../.oughta/rigs/help_topics_match_exactly/test.rs"]
mod help_topics_match_exactly;
#[path = "../.oughta/rigs/help_triage_explains_what_isnt_a_verdict/test.rs"]
mod help_triage_explains_what_isnt_a_verdict;
#[path = "../.oughta/rigs/help_triage_lists_error_causes/test.rs"]
mod help_triage_lists_error_causes;
#[path = "../.oughta/rigs/help_triage_teaches_investigation/test.rs"]
mod help_triage_teaches_investigation;
#[path = "../.oughta/rigs/help_upgrade_says_what_to_change/test.rs"]
mod help_upgrade_says_what_to_change;
#[path = "../.oughta/rigs/helper_functions_typed/test.rs"]
mod helper_functions_typed;
#[path = "../.oughta/rigs/history_append_reads_nothing/test.rs"]
mod history_append_reads_nothing;
#[path = "../.oughta/rigs/history_cut_line_loses_only_itself/test.rs"]
mod history_cut_line_loses_only_itself;
#[path = "../.oughta/rigs/history_grouped_by_ought/test.rs"]
mod history_grouped_by_ought;
#[path = "../.oughta/rigs/history_includes_wip_oughts/test.rs"]
mod history_includes_wip_oughts;
#[path = "../.oughta/rigs/history_json_lists_readings_oldest_first/test.rs"]
mod history_json_lists_readings_oldest_first;
#[path = "../.oughta/rigs/history_json_lists_unread_oughts/test.rs"]
mod history_json_lists_unread_oughts;
#[path = "../.oughta/rigs/history_lists_recent_readings/test.rs"]
mod history_lists_recent_readings;
#[path = "../.oughta/rigs/history_n_is_at_least_one/test.rs"]
mod history_n_is_at_least_one;
#[path = "../.oughta/rigs/history_no_readings_yet/test.rs"]
mod history_no_readings_yet;
#[path = "../.oughta/rigs/history_reading_lines/test.rs"]
mod history_reading_lines;
#[path = "../.oughta/rigs/history_reads_unknown_fields/test.rs"]
mod history_reads_unknown_fields;
#[path = "../.oughta/rigs/history_records_only_readings/test.rs"]
mod history_records_only_readings;
#[path = "../.oughta/rigs/history_stats_format/test.rs"]
mod history_stats_format;
#[path = "../.oughta/rigs/history_stats_median_and_skips/test.rs"]
mod history_stats_median_and_skips;
#[path = "../.oughta/rigs/history_stats_per_rig_version/test.rs"]
mod history_stats_per_rig_version;
#[path = "../.oughta/rigs/history_stats_shortens_any_rig_hash/test.rs"]
mod history_stats_shortens_any_rig_hash;
#[path = "../.oughta/rigs/history_unknown_verdict_shown_as_error/test.rs"]
mod history_unknown_verdict_shown_as_error;
#[path = "../.oughta/rigs/history_unreadable_line_warning/test.rs"]
mod history_unreadable_line_warning;
#[path = "../.oughta/rigs/identity_is_the_name/test.rs"]
mod identity_is_the_name;
#[path = "../.oughta/rigs/ignored_link_skipped/test.rs"]
mod ignored_link_skipped;
#[path = "../.oughta/rigs/init_agent_files_hint_wording/test.rs"]
mod init_agent_files_hint_wording;
#[path = "../.oughta/rigs/init_agents_md_added_by_default/test.rs"]
mod init_agents_md_added_by_default;
#[path = "../.oughta/rigs/init_agents_md_added_or_updated/test.rs"]
mod init_agents_md_added_or_updated;
#[path = "../.oughta/rigs/init_agents_md_left_as_it_is/test.rs"]
mod init_agents_md_left_as_it_is;
#[path = "../.oughta/rigs/init_agents_md_no_says_skipped/test.rs"]
mod init_agents_md_no_says_skipped;
#[path = "../.oughta/rigs/init_appends_missing_gitignore_lines/test.rs"]
mod init_appends_missing_gitignore_lines;
#[path = "../.oughta/rigs/init_appends_section_after_a_blank_line/test.rs"]
mod init_appends_section_after_a_blank_line;
#[path = "../.oughta/rigs/init_asks_only_on_a_terminal/test.rs"]
mod init_asks_only_on_a_terminal;
#[path = "../.oughta/rigs/init_checks_the_lock/test.rs"]
mod init_checks_the_lock;
#[path = "../.oughta/rigs/init_ci_installs_pinned_release/test.rs"]
mod init_ci_installs_pinned_release;
#[path = "../.oughta/rigs/init_ci_not_set_up_lines/test.rs"]
mod init_ci_not_set_up_lines;
#[path = "../.oughta/rigs/init_ci_workflow_drills_on_three_systems/test.rs"]
mod init_ci_workflow_drills_on_three_systems;
#[path = "../.oughta/rigs/init_completes_an_existing_nested_project/test.rs"]
mod init_completes_an_existing_nested_project;
#[path = "../.oughta/rigs/init_creates_folders_before_checking_the_lock/test.rs"]
mod init_creates_folders_before_checking_the_lock;
#[path = "../.oughta/rigs/init_creates_what_is_missing/test.rs"]
mod init_creates_what_is_missing;
#[path = "../.oughta/rigs/init_diff_marks_lines/test.rs"]
mod init_diff_marks_lines;
#[path = "../.oughta/rigs/init_diffs_a_changed_workflow/test.rs"]
mod init_diffs_a_changed_workflow;
#[path = "../.oughta/rigs/init_e0801_names_the_outer_project/test.rs"]
mod init_e0801_names_the_outer_project;
#[path = "../.oughta/rigs/init_e0802_on_unmatched_markers/test.rs"]
mod init_e0802_on_unmatched_markers;
#[path = "../.oughta/rigs/init_empty_agents_md_gets_only_the_section/test.rs"]
mod init_empty_agents_md_gets_only_the_section;
#[path = "../.oughta/rigs/init_flag_values_lowercase/test.rs"]
mod init_flag_values_lowercase;
#[path = "../.oughta/rigs/init_help_says_what_happens_without_a_terminal/test.rs"]
mod init_help_says_what_happens_without_a_terminal;
#[path = "../.oughta/rigs/init_keeps_line_endings/test.rs"]
mod init_keeps_line_endings;
#[path = "../.oughta/rigs/init_keeps_lock_rigs_shared_and_state/test.rs"]
mod init_keeps_lock_rigs_shared_and_state;
#[path = "../.oughta/rigs/init_new_project_refuses_unmatched_markers/test.rs"]
mod init_new_project_refuses_unmatched_markers;
#[path = "../.oughta/rigs/init_offers_migration_when_spec_empty/test.rs"]
mod init_offers_migration_when_spec_empty;
#[path = "../.oughta/rigs/init_prints_one_line_per_change/test.rs"]
mod init_prints_one_line_per_change;
#[path = "../.oughta/rigs/init_refuses_a_nested_project/test.rs"]
mod init_refuses_a_nested_project;
#[path = "../.oughta/rigs/init_says_who_reviews_what/test.rs"]
mod init_says_who_reviews_what;
#[path = "../.oughta/rigs/init_skips_settled_questions/test.rs"]
mod init_skips_settled_questions;
#[path = "../.oughta/rigs/init_unmatched_markers_refused_only_when_writing/test.rs"]
mod init_unmatched_markers_refused_only_when_writing;
#[path = "../.oughta/rigs/init_unreadable_agents_md_refused_only_when_writing/test.rs"]
mod init_unreadable_agents_md_refused_only_when_writing;
#[path = "../.oughta/rigs/init_without_terminal_never_prompts/test.rs"]
mod init_without_terminal_never_prompts;
#[path = "../.oughta/rigs/init_workflow_cancels_superseded_runs/test.rs"]
mod init_workflow_cancels_superseded_runs;
#[path = "../.oughta/rigs/init_workflow_installs_the_project_version/test.rs"]
mod init_workflow_installs_the_project_version;
#[path = "../.oughta/rigs/init_workflow_left_or_replaced/test.rs"]
mod init_workflow_left_or_replaced;
#[path = "../.oughta/rigs/init_workflow_reruns_stranded_jobs/test.rs"]
mod init_workflow_reruns_stranded_jobs;
#[path = "../.oughta/rigs/init_workflow_runs_every_system/test.rs"]
mod init_workflow_runs_every_system;
#[path = "../.oughta/rigs/init_workflow_token_reads_only/test.rs"]
mod init_workflow_token_reads_only;
#[path = "../.oughta/rigs/init_works_with_a_broken_spec/test.rs"]
mod init_works_with_a_broken_spec;
#[path = "../.oughta/rigs/init_writes_only_the_marked_agents_section/test.rs"]
mod init_writes_only_the_marked_agents_section;
#[path = "../.oughta/rigs/init_writes_through_symlinks/test.rs"]
mod init_writes_through_symlinks;
#[path = "../.oughta/rigs/interrupt_ends_a_stuck_rig/test.rs"]
mod interrupt_ends_a_stuck_rig;
#[path = "../.oughta/rigs/interrupt_message/test.rs"]
mod interrupt_message;
#[path = "../.oughta/rigs/interrupt_reaps_only_adopted_orphans/test.rs"]
mod interrupt_reaps_only_adopted_orphans;
#[path = "../.oughta/rigs/invoking_linked_where_events_need_it/test.rs"]
mod invoking_linked_where_events_need_it;
#[path = "../.oughta/rigs/is_running_missing_path/test.rs"]
mod is_running_missing_path;
#[path = "../.oughta/rigs/json_decode_invalid_is_error/test.rs"]
mod json_decode_invalid_is_error;
#[path = "../.oughta/rigs/json_detail_as_in_human_output/test.rs"]
mod json_detail_as_in_human_output;
#[path = "../.oughta/rigs/json_errors_go_to_stdout/test.rs"]
mod json_errors_go_to_stdout;
#[path = "../.oughta/rigs/json_module_available/test.rs"]
mod json_module_available;
#[path = "../.oughta/rigs/json_value_errors_name_the_part/test.rs"]
mod json_value_errors_name_the_part;
#[path = "../.oughta/rigs/labels_have_fixed_symbols/test.rs"]
mod labels_have_fixed_symbols;
#[path = "../.oughta/rigs/last_json_bad_verdict_or_time/test.rs"]
mod last_json_bad_verdict_or_time;
#[path = "../.oughta/rigs/last_json_records_the_last_reading/test.rs"]
mod last_json_records_the_last_reading;
#[path = "../.oughta/rigs/linked_rig_folder_is_broken/test.rs"]
mod linked_rig_folder_is_broken;
#[path = "../.oughta/rigs/list_files_lists_project_files/test.rs"]
mod list_files_lists_project_files;
#[path = "../.oughta/rigs/listing_on_every_context/test.rs"]
mod listing_on_every_context;
#[path = "../.oughta/rigs/load_path_dot_prefix/test.rs"]
mod load_path_dot_prefix;
#[path = "../.oughta/rigs/load_paths_from_folder_roots/test.rs"]
mod load_paths_from_folder_roots;
#[path = "../.oughta/rigs/load_rig_by_ought_name/test.rs"]
mod load_rig_by_ought_name;
#[path = "../.oughta/rigs/load_rig_name_wording/test.rs"]
mod load_rig_name_wording;
#[path = "../.oughta/rigs/lock_conflict_checked_first/test.rs"]
mod lock_conflict_checked_first;
#[path = "../.oughta/rigs/lock_entry_names_are_ought_names/test.rs"]
mod lock_entry_names_are_ought_names;
#[path = "../.oughta/rigs/lock_handles_loaded_rigs_first/test.rs"]
mod lock_handles_loaded_rigs_first;
#[path = "../.oughta/rigs/lock_holds_only_hashes/test.rs"]
mod lock_holds_only_hashes;
#[path = "../.oughta/rigs/lock_keeps_entries_of_untargeted_oughts/test.rs"]
mod lock_keeps_entries_of_untargeted_oughts;
#[path = "../.oughta/rigs/lock_keeps_rig_folders_without_oughts_folder/test.rs"]
mod lock_keeps_rig_folders_without_oughts_folder;
#[path = "../.oughta/rigs/lock_kept_folders_entries_removed/test.rs"]
mod lock_kept_folders_entries_removed;
#[path = "../.oughta/rigs/lock_keys_never_collide/test.rs"]
mod lock_keys_never_collide;
#[path = "../.oughta/rigs/lock_line_only_for_changed_entries/test.rs"]
mod lock_line_only_for_changed_entries;
#[path = "../.oughta/rigs/lock_locks_what_it_can/test.rs"]
mod lock_locks_what_it_can;
#[path = "../.oughta/rigs/lock_names_first_mismatch/test.rs"]
mod lock_names_first_mismatch;
#[path = "../.oughta/rigs/lock_needs_no_second_run/test.rs"]
mod lock_needs_no_second_run;
#[path = "../.oughta/rigs/lock_never_reads_the_subject/test.rs"]
mod lock_never_reads_the_subject;
#[path = "../.oughta/rigs/lock_nothing_to_lock/test.rs"]
mod lock_nothing_to_lock;
#[path = "../.oughta/rigs/lock_orphan_folder_lines/test.rs"]
mod lock_orphan_folder_lines;
#[path = "../.oughta/rigs/lock_output_drops_control_characters/test.rs"]
mod lock_output_drops_control_characters;
#[path = "../.oughta/rigs/lock_prose_and_rig_changed/test.rs"]
mod lock_prose_and_rig_changed;
#[path = "../.oughta/rigs/lock_refusal_lines/test.rs"]
mod lock_refusal_lines;
#[path = "../.oughta/rigs/lock_refused_keeps_old_entry/test.rs"]
mod lock_refused_keeps_old_entry;
#[path = "../.oughta/rigs/lock_refuses_boundary_change_during_drill/test.rs"]
mod lock_refuses_boundary_change_during_drill;
#[path = "../.oughta/rigs/lock_removed_lists_lock_entries/test.rs"]
mod lock_removed_lists_lock_entries;
#[path = "../.oughta/rigs/lock_removing_entries_is_not_nothing/test.rs"]
mod lock_removing_entries_is_not_nothing;
#[path = "../.oughta/rigs/lock_reruns_drill_cases/test.rs"]
mod lock_reruns_drill_cases;
#[path = "../.oughta/rigs/lock_rewritten_in_its_layout/test.rs"]
mod lock_rewritten_in_its_layout;
#[path = "../.oughta/rigs/lock_summary_after_an_upgrade/test.rs"]
mod lock_summary_after_an_upgrade;
#[path = "../.oughta/rigs/lock_summary_entry_format/test.rs"]
mod lock_summary_entry_format;
#[path = "../.oughta/rigs/lock_summary_intent_only_changes/test.rs"]
mod lock_summary_intent_only_changes;
#[path = "../.oughta/rigs/lock_summary_lists_requirement_changes/test.rs"]
mod lock_summary_lists_requirement_changes;
#[path = "../.oughta/rigs/lock_summary_nothing_changed/test.rs"]
mod lock_summary_nothing_changed;
#[path = "../.oughta/rigs/lock_summary_order/test.rs"]
mod lock_summary_order;
#[path = "../.oughta/rigs/lock_summary_removed_by_name/test.rs"]
mod lock_summary_removed_by_name;
#[path = "../.oughta/rigs/lock_summary_renamed/test.rs"]
mod lock_summary_renamed;
#[path = "../.oughta/rigs/lock_summary_rig_only_changes/test.rs"]
mod lock_summary_rig_only_changes;
#[path = "../.oughta/rigs/lock_unlocked_wip_line/test.rs"]
mod lock_unlocked_wip_line;
#[path = "../.oughta/rigs/machine_recipe_reads_a_host/test.rs"]
mod machine_recipe_reads_a_host;
#[path = "../.oughta/rigs/machine_recipe_unreachable_host_is_unknown/test.rs"]
mod machine_recipe_unreachable_host_is_unknown;
#[path = "../.oughta/rigs/main_builds_the_rig/test.rs"]
mod main_builds_the_rig;
#[path = "../.oughta/rigs/manual_check_signoff_cycle/test.rs"]
mod manual_check_signoff_cycle;
#[path = "../.oughta/rigs/meta_ought_recipe_works_in_a_subfolder/test.rs"]
mod meta_ought_recipe_works_in_a_subfolder;
#[path = "../.oughta/rigs/minimal_environment_is_exactly_these/test.rs"]
mod minimal_environment_is_exactly_these;
#[path = "../.oughta/rigs/minimal_environment_names_exact_on_unix/test.rs"]
mod minimal_environment_names_exact_on_unix;
#[path = "../.oughta/rigs/miscased_rig_folder_is_broken/test.rs"]
mod miscased_rig_folder_is_broken;
#[path = "../.oughta/rigs/mismatch_kind_names/test.rs"]
mod mismatch_kind_names;
#[path = "../.oughta/rigs/missing_anyway_hint_once/test.rs"]
mod missing_anyway_hint_once;
#[path = "../.oughta/rigs/missing_until_locked/test.rs"]
mod missing_until_locked;
#[path = "../.oughta/rigs/missing_without_rig_says_build_it/test.rs"]
mod missing_without_rig_says_build_it;
#[path = "../.oughta/rigs/model_judge_recipe_reads_the_answer/test.rs"]
mod model_judge_recipe_reads_the_answer;
#[path = "../.oughta/rigs/modified_accepted_by_lock/test.rs"]
mod modified_accepted_by_lock;
#[path = "../.oughta/rigs/more_values_print_readably/test.rs"]
mod more_values_print_readably;
#[path = "../.oughta/rigs/names_are_safe_rig_folders/test.rs"]
mod names_are_safe_rig_folders;
#[path = "../.oughta/rigs/names_say_what_they_are/test.rs"]
mod names_say_what_they_are;
#[path = "../.oughta/rigs/nested_functions_of_the_same_name_are_not_recursion/test.rs"]
mod nested_functions_of_the_same_name_are_not_recursion;
#[path = "../.oughta/rigs/nested_run_error_wording/test.rs"]
mod nested_run_error_wording;
#[path = "../.oughta/rigs/nested_runs_of_other_projects_allowed/test.rs"]
mod nested_runs_of_other_projects_allowed;
#[path = "../.oughta/rigs/no_anyway_hint_for_broken/test.rs"]
mod no_anyway_hint_for_broken;
#[path = "../.oughta/rigs/no_async_runtime/test.rs"]
mod no_async_runtime;
#[path = "../.oughta/rigs/no_backwards_compatibility_before_1_0/test.rs"]
mod no_backwards_compatibility_before_1_0;
#[path = "../.oughta/rigs/no_ci_mode/test.rs"]
mod no_ci_mode;
#[path = "../.oughta/rigs/no_command_prints_the_help/test.rs"]
mod no_command_prints_the_help;
#[path = "../.oughta/rigs/no_daemon_scheduler_or_watcher/test.rs"]
mod no_daemon_scheduler_or_watcher;
#[path = "../.oughta/rigs/no_git_needed/test.rs"]
mod no_git_needed;
#[path = "../.oughta/rigs/no_llm_or_network_calls/test.rs"]
mod no_llm_or_network_calls;
#[path = "../.oughta/rigs/no_performance_thresholds/test.rs"]
mod no_performance_thresholds;
#[path = "../.oughta/rigs/no_project_error_wording/test.rs"]
mod no_project_error_wording;
#[path = "../.oughta/rigs/no_run_command_as_verdict/test.rs"]
mod no_run_command_as_verdict;
#[path = "../.oughta/rigs/no_vendor_favored/test.rs"]
mod no_vendor_favored;
#[path = "../.oughta/rigs/not_read_hint_includes_drift/test.rs"]
mod not_read_hint_includes_drift;
#[path = "../.oughta/rigs/not_run_output_says_how_to_run_it/test.rs"]
mod not_run_output_says_how_to_run_it;
#[path = "../.oughta/rigs/nothing_checked_summary/test.rs"]
mod nothing_checked_summary;
#[path = "../.oughta/rigs/nothing_outside_oughta_hashed/test.rs"]
mod nothing_outside_oughta_hashed;
#[path = "../.oughta/rigs/npm_launcher_downloads_nothing/test.rs"]
mod npm_launcher_downloads_nothing;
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
#[path = "../.oughta/rigs/one_warning/test.rs"]
mod one_warning;
#[path = "../.oughta/rigs/one_yaml_document/test.rs"]
mod one_yaml_document;
#[path = "../.oughta/rigs/only_ok_read_by_default/test.rs"]
mod only_ok_read_by_default;
#[path = "../.oughta/rigs/only_three_fields/test.rs"]
mod only_three_fields;
#[path = "../.oughta/rigs/only_yaml_files_are_read/test.rs"]
mod only_yaml_files_are_read;
#[path = "../.oughta/rigs/optional_env_var_default/test.rs"]
mod optional_env_var_default;
#[path = "../.oughta/rigs/orphans_count_only_without_targets/test.rs"]
mod orphans_count_only_without_targets;
#[path = "../.oughta/rigs/orphans_listed_last/test.rs"]
mod orphans_listed_last;
#[path = "../.oughta/rigs/orphans_removed_by_full_lock/test.rs"]
mod orphans_removed_by_full_lock;
#[path = "../.oughta/rigs/orphans_sorted_and_found_by_folder/test.rs"]
mod orphans_sorted_and_found_by_folder;
#[path = "../.oughta/rigs/other_commands_exit_0_unless_error/test.rs"]
mod other_commands_exit_0_unless_error;
#[path = "../.oughta/rigs/other_rig_context/test.rs"]
mod other_rig_context;
#[path = "../.oughta/rigs/other_rig_errors_say_why/test.rs"]
mod other_rig_errors_say_why;
#[path = "../.oughta/rigs/ought_guard_holds_the_run_pid/test.rs"]
mod ought_guard_holds_the_run_pid;
#[path = "../.oughta/rigs/oughts_file_refused/test.rs"]
mod oughts_file_refused;
#[path = "../.oughta/rigs/oughts_run_in_parallel/test.rs"]
mod oughts_run_in_parallel;
#[path = "../.oughta/rigs/output_in_tree_order/test.rs"]
mod output_in_tree_order;
#[path = "../.oughta/rigs/output_shown_without_v_only_for_failures/test.rs"]
mod output_shown_without_v_only_for_failures;
#[path = "../.oughta/rigs/output_snapshots_pinned/test.rs"]
mod output_snapshots_pinned;
#[path = "../.oughta/rigs/outside_tests_line_under_the_reading/test.rs"]
mod outside_tests_line_under_the_reading;
#[path = "../.oughta/rigs/outside_tests_line_when_locking/test.rs"]
mod outside_tests_line_when_locking;
#[path = "../.oughta/rigs/outside_tests_only_from_probes/test.rs"]
mod outside_tests_only_from_probes;
#[path = "../.oughta/rigs/own_state_read_under_guard/test.rs"]
mod own_state_read_under_guard;
#[path = "../.oughta/rigs/own_work_grows_linearly/test.rs"]
mod own_work_grows_linearly;
#[path = "../.oughta/rigs/package_metadata_uses_project_wording/test.rs"]
mod package_metadata_uses_project_wording;
#[path = "../.oughta/rigs/packages_name_the_repository/test.rs"]
mod packages_name_the_repository;
#[path = "../.oughta/rigs/parameter_names_decide_injection/test.rs"]
mod parameter_names_decide_injection;
#[path = "../.oughta/rigs/parameter_type_wording/test.rs"]
mod parameter_type_wording;
#[path = "../.oughta/rigs/pass_with_drift_hint/test.rs"]
mod pass_with_drift_hint;
#[path = "../.oughta/rigs/pinning_recipe_passes_and_fails_with_docker/test.rs"]
mod pinning_recipe_passes_and_fails_with_docker;
#[path = "../.oughta/rigs/pinning_recipe_without_docker_is_unknown/test.rs"]
mod pinning_recipe_without_docker_is_unknown;
#[path = "../.oughta/rigs/pinning_without_containers/test.rs"]
mod pinning_without_containers;
#[path = "../.oughta/rigs/previous_reading_under_current_hashes/test.rs"]
mod previous_reading_under_current_hashes;
#[path = "../.oughta/rigs/previous_verdict_needs_matching_hashes/test.rs"]
mod previous_verdict_needs_matching_hashes;
#[path = "../.oughta/rigs/principles_fast_without_rushing/test.rs"]
mod principles_fast_without_rushing;
#[path = "../.oughta/rigs/principles_note_lists_principles_and_non_goals/test.rs"]
mod principles_note_lists_principles_and_non_goals;
#[path = "../.oughta/rigs/print_output_kept_with_reading/test.rs"]
mod print_output_kept_with_reading;
#[path = "../.oughta/rigs/printed_output_block/test.rs"]
mod printed_output_block;
#[path = "../.oughta/rigs/probe_limit_starts_at_the_probe/test.rs"]
mod probe_limit_starts_at_the_probe;
#[path = "../.oughta/rigs/probe_required_with_positive_timeout/test.rs"]
mod probe_required_with_positive_timeout;
#[path = "../.oughta/rigs/probe_timeout_wording/test.rs"]
mod probe_timeout_wording;
#[path = "../.oughta/rigs/probe_verdicts_map_to_results/test.rs"]
mod probe_verdicts_map_to_results;
#[path = "../.oughta/rigs/project_root_found_walking_up/test.rs"]
mod project_root_found_walking_up;
#[path = "../.oughta/rigs/project_text_shown_without_control_characters/test.rs"]
mod project_text_shown_without_control_characters;
#[path = "../.oughta/rigs/prose_hashes_normalized/test.rs"]
mod prose_hashes_normalized;
#[path = "../.oughta/rigs/publish_tools_pinned_exactly/test.rs"]
mod publish_tools_pinned_exactly;
#[path = "../.oughta/rigs/pure_rust_no_c_dependencies/test.rs"]
mod pure_rust_no_c_dependencies;
#[path = "../.oughta/rigs/read_detail_order/test.rs"]
mod read_detail_order;
#[path = "../.oughta/rigs/read_file_returns_results/test.rs"]
mod read_file_returns_results;
#[path = "../.oughta/rigs/read_file_text_unchanged/test.rs"]
mod read_file_text_unchanged;
#[path = "../.oughta/rigs/read_only_commands_inside_rigs/test.rs"]
mod read_only_commands_inside_rigs;
#[path = "../.oughta/rigs/reading_output_in_order/test.rs"]
mod reading_output_in_order;
#[path = "../.oughta/rigs/readme_benchmarks_compare_with_and_without/test.rs"]
mod readme_benchmarks_compare_with_and_without;
#[path = "../.oughta/rigs/readme_features_list/test.rs"]
mod readme_features_list;
#[path = "../.oughta/rigs/readme_install_lists_every_channel/test.rs"]
mod readme_install_lists_every_channel;
#[path = "../.oughta/rigs/readme_opens_with_project_wording/test.rs"]
mod readme_opens_with_project_wording;
#[path = "../.oughta/rigs/readme_paragraphs_short/test.rs"]
mod readme_paragraphs_short;
#[path = "../.oughta/rigs/readme_quickstart_steps/test.rs"]
mod readme_quickstart_steps;
#[path = "../.oughta/rigs/readme_says_who_reviews_what/test.rs"]
mod readme_says_who_reviews_what;
#[path = "../.oughta/rigs/readme_trusting_the_checks_lists_safeguards/test.rs"]
mod readme_trusting_the_checks_lists_safeguards;
#[path = "../.oughta/rigs/reference_drift_and_verdicts_page/test.rs"]
mod reference_drift_and_verdicts_page;
#[path = "../.oughta/rigs/reference_example_loads/test.rs"]
mod reference_example_loads;
#[path = "../.oughta/rigs/reference_example_shape/test.rs"]
mod reference_example_shape;
#[path = "../.oughta/rigs/reference_json_output_page/test.rs"]
mod reference_json_output_page;
#[path = "../.oughta/rigs/reference_lock_format_page/test.rs"]
mod reference_lock_format_page;
#[path = "../.oughta/rigs/reference_spec_format_page/test.rs"]
mod reference_spec_format_page;
#[path = "../.oughta/rigs/release_builds_are_optimized/test.rs"]
mod release_builds_are_optimized;
#[path = "../.oughta/rigs/release_pins_cargo_dist/test.rs"]
mod release_pins_cargo_dist;
#[path = "../.oughta/rigs/release_plz_only_tags/test.rs"]
mod release_plz_only_tags;
#[path = "../.oughta/rigs/release_plz_runs_one_at_a_time/test.rs"]
mod release_plz_runs_one_at_a_time;
#[path = "../.oughta/rigs/release_publishing_credentials/test.rs"]
mod release_publishing_credentials;
#[path = "../.oughta/rigs/release_runs_on_version_tags/test.rs"]
mod release_runs_on_version_tags;
#[path = "../.oughta/rigs/release_smoke_tested_then_published/test.rs"]
mod release_smoke_tested_then_published;
#[path = "../.oughta/rigs/release_tools_downloaded_verified/test.rs"]
mod release_tools_downloaded_verified;
#[path = "../.oughta/rigs/release_versions_come_from_the_tag/test.rs"]
mod release_versions_come_from_the_tag;
#[path = "../.oughta/rigs/rename_with_folder_keeps_history/test.rs"]
mod rename_with_folder_keeps_history;
#[path = "../.oughta/rigs/reports_come_in_spec_order/test.rs"]
mod reports_come_in_spec_order;
#[path = "../.oughta/rigs/reserved_names_exact/test.rs"]
mod reserved_names_exact;
#[path = "../.oughta/rigs/return_type_wording/test.rs"]
mod return_type_wording;
#[path = "../.oughta/rigs/returning_verdict_error/test.rs"]
mod returning_verdict_error;
#[path = "../.oughta/rigs/rig_annotation_errors_suggest_a_fix/test.rs"]
mod rig_annotation_errors_suggest_a_fix;
#[path = "../.oughta/rigs/rig_api_types_in_annotations/test.rs"]
mod rig_api_types_in_annotations;
#[path = "../.oughta/rigs/rig_blank_reason_is_error/test.rs"]
mod rig_blank_reason_is_error;
#[path = "../.oughta/rigs/rig_builder_call_shapes/test.rs"]
mod rig_builder_call_shapes;
#[path = "../.oughta/rigs/rig_chains_limited_to_1000_links/test.rs"]
mod rig_chains_limited_to_1000_links;
#[path = "../.oughta/rigs/rig_context_type_argument/test.rs"]
mod rig_context_type_argument;
#[path = "../.oughta/rigs/rig_create_context_for_rig_errors/test.rs"]
mod rig_create_context_for_rig_errors;
#[path = "../.oughta/rigs/rig_created_context_in_drill_sees_no_state/test.rs"]
mod rig_created_context_in_drill_sees_no_state;
#[path = "../.oughta/rigs/rig_created_context_mirrors_the_target/test.rs"]
mod rig_created_context_mirrors_the_target;
#[path = "../.oughta/rigs/rig_created_context_typed_any/test.rs"]
mod rig_created_context_typed_any;
#[path = "../.oughta/rigs/rig_ctx_typed_context/test.rs"]
mod rig_ctx_typed_context;
#[path = "../.oughta/rigs/rig_doc_examples_are_valid_rigs/test.rs"]
mod rig_doc_examples_are_valid_rigs;
#[path = "../.oughta/rigs/rig_drill_case_expected_kinds/test.rs"]
mod rig_drill_case_expected_kinds;
#[path = "../.oughta/rigs/rig_drill_error_stops_the_drill/test.rs"]
mod rig_drill_error_stops_the_drill;
#[path = "../.oughta/rigs/rig_drill_mismatch_shows_reason/test.rs"]
mod rig_drill_mismatch_shows_reason;
#[path = "../.oughta/rigs/rig_drill_probe_returns_verdict/test.rs"]
mod rig_drill_probe_returns_verdict;
#[path = "../.oughta/rigs/rig_each_file_evaluated_once/test.rs"]
mod rig_each_file_evaluated_once;
#[path = "../.oughta/rigs/rig_env_not_unicode_reason/test.rs"]
mod rig_env_not_unicode_reason;
#[path = "../.oughta/rigs/rig_env_parameter_names/test.rs"]
mod rig_env_parameter_names;
#[path = "../.oughta/rigs/rig_errors_located_by_file_and_line/test.rs"]
mod rig_errors_located_by_file_and_line;
#[path = "../.oughta/rigs/rig_files_any_line_endings/test.rs"]
mod rig_files_any_line_endings;
#[path = "../.oughta/rigs/rig_files_with_a_byte_order_mark_run/test.rs"]
mod rig_files_with_a_byte_order_mark_run;
#[path = "../.oughta/rigs/rig_functions_defined_with_def/test.rs"]
mod rig_functions_defined_with_def;
#[path = "../.oughta/rigs/rig_globals/test.rs"]
mod rig_globals;
#[path = "../.oughta/rigs/rig_hash_composition/test.rs"]
mod rig_hash_composition;
#[path = "../.oughta/rigs/rig_ignored_files_not_loaded/test.rs"]
mod rig_ignored_files_not_loaded;
#[path = "../.oughta/rigs/rig_lambdas_and_top_level_statements/test.rs"]
mod rig_lambdas_and_top_level_statements;
#[path = "../.oughta/rigs/rig_load_has_five_seconds/test.rs"]
mod rig_load_has_five_seconds;
#[path = "../.oughta/rigs/rig_load_loop_names_file/test.rs"]
mod rig_load_loop_names_file;
#[path = "../.oughta/rigs/rig_load_path_matches_disk_exactly/test.rs"]
mod rig_load_path_matches_disk_exactly;
#[path = "../.oughta/rigs/rig_load_paths_forward_slashes/test.rs"]
mod rig_load_paths_forward_slashes;
#[path = "../.oughta/rigs/rig_methods_return_new_rig/test.rs"]
mod rig_methods_return_new_rig;
#[path = "../.oughta/rigs/rig_missing_env_reason/test.rs"]
mod rig_missing_env_reason;
#[path = "../.oughta/rigs/rig_missing_load_is_broken/test.rs"]
mod rig_missing_load_is_broken;
#[path = "../.oughta/rigs/rig_nesting_limited_to_100_levels/test.rs"]
mod rig_nesting_limited_to_100_levels;
#[path = "../.oughta/rigs/rig_read_file_messages/test.rs"]
mod rig_read_file_messages;
#[path = "../.oughta/rigs/rig_recursion_error_names_function/test.rs"]
mod rig_recursion_error_names_function;
#[path = "../.oughta/rigs/rig_run_command_arguments_checked/test.rs"]
mod rig_run_command_arguments_checked;
#[path = "../.oughta/rigs/rig_run_command_capped_by_function_limit/test.rs"]
mod rig_run_command_capped_by_function_limit;
#[path = "../.oughta/rigs/rig_star_in_rig_folder/test.rs"]
mod rig_star_in_rig_folder;
#[path = "../.oughta/rigs/rig_star_missing_or_ignored_wording/test.rs"]
mod rig_star_missing_or_ignored_wording;
#[path = "../.oughta/rigs/rig_store_record_from_loaded_file/test.rs"]
mod rig_store_record_from_loaded_file;
#[path = "../.oughta/rigs/rig_tests_read_one_cargo_test_run/test.rs"]
mod rig_tests_read_one_cargo_test_run;
#[path = "../.oughta/rigs/rig_timeouts_at_most_i32_max/test.rs"]
mod rig_timeouts_at_most_i32_max;
#[path = "../.oughta/rigs/rig_typecheck_memory_bounded/test.rs"]
mod rig_typecheck_memory_bounded;
#[path = "../.oughta/rigs/rig_uncalled_kind_is_not_a_verdict/test.rs"]
mod rig_uncalled_kind_is_not_a_verdict;
#[path = "../.oughta/rigs/rig_values_print_readably/test.rs"]
mod rig_values_print_readably;
#[path = "../.oughta/rigs/rig_verdict_equality/test.rs"]
mod rig_verdict_equality;
#[path = "../.oughta/rigs/rig_wrong_return_type_at_runtime/test.rs"]
mod rig_wrong_return_type_at_runtime;
#[path = "../.oughta/rigs/rigs_run_in_oughtas_process/test.rs"]
mod rigs_run_in_oughtas_process;
#[path = "../.oughta/rigs/run_command_own_timeout/test.rs"]
mod run_command_own_timeout;
#[path = "../.oughta/rigs/run_command_standard_input/test.rs"]
mod run_command_standard_input;
#[path = "../.oughta/rigs/run_command_timeout_stops_the_whole_tree/test.rs"]
mod run_command_timeout_stops_the_whole_tree;
#[path = "../.oughta/rigs/run_command_working_directory/test.rs"]
mod run_command_working_directory;
#[path = "../.oughta/rigs/run_json_leaves_the_exit_code_to_the_process/test.rs"]
mod run_json_leaves_the_exit_code_to_the_process;
#[path = "../.oughta/rigs/run_json_not_run_rows/test.rs"]
mod run_json_not_run_rows;
#[path = "../.oughta/rigs/run_json_read_at_as_in_last_json/test.rs"]
mod run_json_read_at_as_in_last_json;
#[path = "../.oughta/rigs/run_json_read_rows/test.rs"]
mod run_json_read_rows;
#[path = "../.oughta/rigs/run_json_row_common_fields/test.rs"]
mod run_json_row_common_fields;
#[path = "../.oughta/rigs/run_json_skipped_rows/test.rs"]
mod run_json_skipped_rows;
#[path = "../.oughta/rigs/run_json_top_level/test.rs"]
mod run_json_top_level;
#[path = "../.oughta/rigs/run_leaves_out_unlocked_wip/test.rs"]
mod run_leaves_out_unlocked_wip;
#[path = "../.oughta/rigs/run_output_lists_concrete_oughts/test.rs"]
mod run_output_lists_concrete_oughts;
#[path = "../.oughta/rigs/run_waiting_for_lock_uses_the_new_lock/test.rs"]
mod run_waiting_for_lock_uses_the_new_lock;
#[path = "../.oughta/rigs/runs_wait_for_lock_and_lock_never_waits/test.rs"]
mod runs_wait_for_lock_and_lock_never_waits;
#[path = "../.oughta/rigs/rust_cookbook_keeps_checker_dependencies_apart/test.rs"]
mod rust_cookbook_keeps_checker_dependencies_apart;
#[path = "../.oughta/rigs/rust_cookbook_runs_the_test_target_once/test.rs"]
mod rust_cookbook_runs_the_test_target_once;
#[path = "../.oughta/rigs/sensor_recipe_reads_a_hub/test.rs"]
mod sensor_recipe_reads_a_hub;
#[path = "../.oughta/rigs/service_recipe_drives_a_service/test.rs"]
mod service_recipe_drives_a_service;
#[path = "../.oughta/rigs/shared_changed_fires_on_any_change/test.rs"]
mod shared_changed_fires_on_any_change;
#[path = "../.oughta/rigs/shared_fixtures_created_once_per_run/test.rs"]
mod shared_fixtures_created_once_per_run;
#[path = "../.oughta/rigs/shared_function_builds_a_whole_rig/test.rs"]
mod shared_function_builds_a_whole_rig;
#[path = "../.oughta/rigs/shared_run_tests_needs_a_matching_test/test.rs"]
mod shared_run_tests_needs_a_matching_test;
#[path = "../.oughta/rigs/single_binary_crate/test.rs"]
mod single_binary_crate;
#[path = "../.oughta/rigs/skip_before_first_reading/test.rs"]
mod skip_before_first_reading;
#[path = "../.oughta/rigs/skip_cue_runs_probes_directly/test.rs"]
mod skip_cue_runs_probes_directly;
#[path = "../.oughta/rigs/skipped_drifted_verdict_says_its_drift/test.rs"]
mod skipped_drifted_verdict_says_its_drift;
#[path = "../.oughta/rigs/skipped_failure_shows_its_reason/test.rs"]
mod skipped_failure_shows_its_reason;
#[path = "../.oughta/rigs/skipped_without_a_reading_fails/test.rs"]
mod skipped_without_a_reading_fails;
#[path = "../.oughta/rigs/slow_cue_reason_says_the_fix/test.rs"]
mod slow_cue_reason_says_the_fix;
#[path = "../.oughta/rigs/slow_ought_recipe_checks_links/test.rs"]
mod slow_ought_recipe_checks_links;
#[path = "../.oughta/rigs/spec_crlf_and_bom_load_alike/test.rs"]
mod spec_crlf_and_bom_load_alike;
#[path = "../.oughta/rigs/spec_e0301_invalid_yaml/test.rs"]
mod spec_e0301_invalid_yaml;
#[path = "../.oughta/rigs/spec_e0301_nested_too_deep/test.rs"]
mod spec_e0301_nested_too_deep;
#[path = "../.oughta/rigs/spec_e0301_not_utf8/test.rs"]
mod spec_e0301_not_utf8;
#[path = "../.oughta/rigs/spec_e0301_plain_parser_messages/test.rs"]
mod spec_e0301_plain_parser_messages;
#[path = "../.oughta/rigs/spec_e0301_says_to_quote/test.rs"]
mod spec_e0301_says_to_quote;
#[path = "../.oughta/rigs/spec_e0302_yml_anywhere/test.rs"]
mod spec_e0302_yml_anywhere;
#[path = "../.oughta/rigs/spec_e0303_not_a_field/test.rs"]
mod spec_e0303_not_a_field;
#[path = "../.oughta/rigs/spec_e0304_intent/test.rs"]
mod spec_e0304_intent;
#[path = "../.oughta/rigs/spec_e0305_checked/test.rs"]
mod spec_e0305_checked;
#[path = "../.oughta/rigs/spec_e0307_wip/test.rs"]
mod spec_e0307_wip;
#[path = "../.oughta/rigs/spec_e0309_empty_file/test.rs"]
mod spec_e0309_empty_file;
#[path = "../.oughta/rigs/spec_e0311_says_why/test.rs"]
mod spec_e0311_says_why;
#[path = "../.oughta/rigs/spec_e0312_first_and_second/test.rs"]
mod spec_e0312_first_and_second;
#[path = "../.oughta/rigs/spec_e0313_not_a_map/test.rs"]
mod spec_e0313_not_a_map;
#[path = "../.oughta/rigs/spec_e0315_link_checked_out_as_a_file/test.rs"]
mod spec_e0315_link_checked_out_as_a_file;
#[path = "../.oughta/rigs/spec_empty_spec_shows_nothing/test.rs"]
mod spec_empty_spec_shows_nothing;
#[path = "../.oughta/rigs/spec_error_locations/test.rs"]
mod spec_error_locations;
#[path = "../.oughta/rigs/spec_gitignore_negation_follows_git/test.rs"]
mod spec_gitignore_negation_follows_git;
#[path = "../.oughta/rigs/spec_lock_e0501_conflict/test.rs"]
mod spec_lock_e0501_conflict;
#[path = "../.oughta/rigs/spec_lock_e0502_damaged/test.rs"]
mod spec_lock_e0502_damaged;
#[path = "../.oughta/rigs/spec_lock_e0502_plain_messages/test.rs"]
mod spec_lock_e0502_plain_messages;
#[path = "../.oughta/rigs/spec_lock_e0503_newer/test.rs"]
mod spec_lock_e0503_newer;
#[path = "../.oughta/rigs/spec_lock_e0504_older/test.rs"]
mod spec_lock_e0504_older;
#[path = "../.oughta/rigs/spec_lock_missing_is_empty/test.rs"]
mod spec_lock_missing_is_empty;
#[path = "../.oughta/rigs/spec_lock_text_layout/test.rs"]
mod spec_lock_text_layout;
#[path = "../.oughta/rigs/spec_lock_written_atomically/test.rs"]
mod spec_lock_written_atomically;
#[path = "../.oughta/rigs/spec_other_files_ignored/test.rs"]
mod spec_other_files_ignored;
#[path = "../.oughta/rigs/spec_paths_never_verbatim/test.rs"]
mod spec_paths_never_verbatim;
#[path = "../.oughta/rigs/spec_prose_hash_golden/test.rs"]
mod spec_prose_hash_golden;
#[path = "../.oughta/rigs/spec_reads_ignored_files/test.rs"]
mod spec_reads_ignored_files;
#[path = "../.oughta/rigs/spec_rig_hash_file_encoding/test.rs"]
mod spec_rig_hash_file_encoding;
#[path = "../.oughta/rigs/spec_root_needs_a_dot_oughta_directory/test.rs"]
mod spec_root_needs_a_dot_oughta_directory;
#[path = "../.oughta/rigs/spec_targets_each_once_in_spec_order/test.rs"]
mod spec_targets_each_once_in_spec_order;
#[path = "../.oughta/rigs/spec_wip_false_cant_undo_an_ancestor/test.rs"]
mod spec_wip_false_cant_undo_an_ancestor;
#[path = "../.oughta/rigs/spec_yaml_1_2_core_schema/test.rs"]
mod spec_yaml_1_2_core_schema;
#[path = "../.oughta/rigs/stale_names_what_changed/test.rs"]
mod stale_names_what_changed;
#[path = "../.oughta/rigs/standard_starlark_dialect/test.rs"]
mod standard_starlark_dialect;
#[path = "../.oughta/rigs/starlark_crate_pinned/test.rs"]
mod starlark_crate_pinned;
#[path = "../.oughta/rigs/starlark_errors_say_the_way_around/test.rs"]
mod starlark_errors_say_the_way_around;
#[path = "../.oughta/rigs/starts_only_rig_commands/test.rs"]
mod starts_only_rig_commands;
#[path = "../.oughta/rigs/state_json_files_format/test.rs"]
mod state_json_files_format;
#[path = "../.oughta/rigs/state_lives_in_its_rig_folder/test.rs"]
mod state_lives_in_its_rig_folder;
#[path = "../.oughta/rigs/state_missing_or_mistyped_field_is_damaged/test.rs"]
mod state_missing_or_mistyped_field_is_damaged;
#[path = "../.oughta/rigs/state_of_each_rig_must_be_ignored/test.rs"]
mod state_of_each_rig_must_be_ignored;
#[path = "../.oughta/rigs/state_stays_in_the_rig_folder/test.rs"]
mod state_stays_in_the_rig_folder;
#[path = "../.oughta/rigs/state_times_in_utc/test.rs"]
mod state_times_in_utc;
#[path = "../.oughta/rigs/state_unknown_field_is_damaged/test.rs"]
mod state_unknown_field_is_damaged;
#[path = "../.oughta/rigs/state_written_atomically/test.rs"]
mod state_written_atomically;
#[path = "../.oughta/rigs/status_and_history_change_no_files/test.rs"]
mod status_and_history_change_no_files;
#[path = "../.oughta/rigs/status_and_history_take_no_guards/test.rs"]
mod status_and_history_take_no_guards;
#[path = "../.oughta/rigs/status_depth_from_the_root/test.rs"]
mod status_depth_from_the_root;
#[path = "../.oughta/rigs/status_depth_with_drift/test.rs"]
mod status_depth_with_drift;
#[path = "../.oughta/rigs/status_depth_zero_without_targets/test.rs"]
mod status_depth_zero_without_targets;
#[path = "../.oughta/rigs/status_drift_details/test.rs"]
mod status_drift_details;
#[path = "../.oughta/rigs/status_filters_drift_and_depth/test.rs"]
mod status_filters_drift_and_depth;
#[path = "../.oughta/rigs/status_json_abstract_fields/test.rs"]
mod status_json_abstract_fields;
#[path = "../.oughta/rigs/status_json_agent_example/test.rs"]
mod status_json_agent_example;
#[path = "../.oughta/rigs/status_json_concrete_fields/test.rs"]
mod status_json_concrete_fields;
#[path = "../.oughta/rigs/status_json_flat_tree_order/test.rs"]
mod status_json_flat_tree_order;
#[path = "../.oughta/rigs/status_json_ignores_verbose/test.rs"]
mod status_json_ignores_verbose;
#[path = "../.oughta/rigs/status_json_prose_normalized/test.rs"]
mod status_json_prose_normalized;
#[path = "../.oughta/rigs/status_json_rig_exists_means_rig_folder/test.rs"]
mod status_json_rig_exists_means_rig_folder;
#[path = "../.oughta/rigs/status_json_top_level/test.rs"]
mod status_json_top_level;
#[path = "../.oughta/rigs/status_json_verdict_counts_only_when_current/test.rs"]
mod status_json_verdict_counts_only_when_current;
#[path = "../.oughta/rigs/status_nothing_to_show/test.rs"]
mod status_nothing_to_show;
#[path = "../.oughta/rigs/status_of_a_target_loads_only_its_rigs/test.rs"]
mod status_of_a_target_loads_only_its_rigs;
#[path = "../.oughta/rigs/status_orphans_need_no_targets/test.rs"]
mod status_orphans_need_no_targets;
#[path = "../.oughta/rigs/status_shows_drift_and_last_verdicts/test.rs"]
mod status_shows_drift_and_last_verdicts;
#[path = "../.oughta/rigs/status_shows_the_tree/test.rs"]
mod status_shows_the_tree;
#[path = "../.oughta/rigs/status_target_views/test.rs"]
mod status_target_views;
#[path = "../.oughta/rigs/status_unknown_group_reason/test.rs"]
mod status_unknown_group_reason;
#[path = "../.oughta/rigs/status_unread_ok_ought/test.rs"]
mod status_unread_ok_ought;
#[path = "../.oughta/rigs/status_verbose_prose_normalized/test.rs"]
mod status_verbose_prose_normalized;
#[path = "../.oughta/rigs/status_wip_details/test.rs"]
mod status_wip_details;
#[path = "../.oughta/rigs/stays_in_two_directories/test.rs"]
mod stays_in_two_directories;
#[path = "../.oughta/rigs/store_ints_of_any_size_read_back/test.rs"]
mod store_ints_of_any_size_read_back;
#[path = "../.oughta/rigs/store_nesting_limited_to_100_levels/test.rs"]
mod store_nesting_limited_to_100_levels;
#[path = "../.oughta/rigs/store_round_trips_nested_records/test.rs"]
mod store_round_trips_nested_records;
#[path = "../.oughta/rigs/store_shared_within_reading/test.rs"]
mod store_shared_within_reading;
#[path = "../.oughta/rigs/store_starts_fresh/test.rs"]
mod store_starts_fresh;
#[path = "../.oughta/rigs/store_typed_by_context/test.rs"]
mod store_typed_by_context;
#[path = "../.oughta/rigs/store_types_conflict_wording/test.rs"]
mod store_types_conflict_wording;
#[path = "../.oughta/rigs/store_write_checked_at_runtime/test.rs"]
mod store_write_checked_at_runtime;
#[path = "../.oughta/rigs/store_write_refuses_what_wouldnt_read_back/test.rs"]
mod store_write_refuses_what_wouldnt_read_back;
#[path = "../.oughta/rigs/stranded_jobs_rerun/test.rs"]
mod stranded_jobs_rerun;
#[path = "../.oughta/rigs/stub_first_makes_red_fail_on_assertions/test.rs"]
mod stub_first_makes_red_fail_on_assertions;
#[path = "../.oughta/rigs/summary_counts_in_order_of_appearance/test.rs"]
mod summary_counts_in_order_of_appearance;
#[path = "../.oughta/rigs/targets_select_by_name/test.rs"]
mod targets_select_by_name;
#[path = "../.oughta/rigs/text_under_a_line_is_not_colored/test.rs"]
mod text_under_a_line_is_not_colored;
#[path = "../.oughta/rigs/timeout_reason/test.rs"]
mod timeout_reason;
#[path = "../.oughta/rigs/toolchain_pinned/test.rs"]
mod toolchain_pinned;
#[path = "../.oughta/rigs/types_required/test.rs"]
mod types_required;
#[path = "../.oughta/rigs/uncallable_verdicts_at_runtime/test.rs"]
mod uncallable_verdicts_at_runtime;
#[path = "../.oughta/rigs/unknown_help_topic_names_the_one_it_resembles/test.rs"]
mod unknown_help_topic_names_the_one_it_resembles;
#[path = "../.oughta/rigs/unknown_help_topic_wording/test.rs"]
mod unknown_help_topic_wording;
#[path = "../.oughta/rigs/unknown_target_error_wording/test.rs"]
mod unknown_target_error_wording;
#[path = "../.oughta/rigs/unmatched_parameter_wording/test.rs"]
mod unmatched_parameter_wording;
#[path = "../.oughta/rigs/unread_doc_line_when_locking/test.rs"]
mod unread_doc_line_when_locking;
#[path = "../.oughta/rigs/unread_ought_makes_parents_unknown/test.rs"]
mod unread_ought_makes_parents_unknown;
#[path = "../.oughta/rigs/unrunnable_drift_error_wording/test.rs"]
mod unrunnable_drift_error_wording;
#[path = "../.oughta/rigs/usage_errors_are_plain_text/test.rs"]
mod usage_errors_are_plain_text;
#[path = "../.oughta/rigs/usage_line_says_oughta/test.rs"]
mod usage_line_says_oughta;
#[path = "../.oughta/rigs/verbose_shows_output_and_cue_times/test.rs"]
mod verbose_shows_output_and_cue_times;
#[path = "../.oughta/rigs/verdict_kind_comparison_at_runtime/test.rs"]
mod verdict_kind_comparison_at_runtime;
#[path = "../.oughta/rigs/verdicts_compare_by_kind/test.rs"]
mod verdicts_compare_by_kind;
#[path = "../.oughta/rigs/version_on_every_command/test.rs"]
mod version_on_every_command;
#[path = "../.oughta/rigs/wheel_binary_is_executable/test.rs"]
mod wheel_binary_is_executable;
#[path = "../.oughta/rigs/wip_abstract_needs_no_children/test.rs"]
mod wip_abstract_needs_no_children;
#[path = "../.oughta/rigs/wip_never_read/test.rs"]
mod wip_never_read;
#[path = "../.oughta/rigs/wip_reaches_down/test.rs"]
mod wip_reaches_down;
#[path = "../.oughta/rigs/wip_still_locked_counts_until_deactivated/test.rs"]
mod wip_still_locked_counts_until_deactivated;
#[path = "../.oughta/rigs/workflow_actions_pinned_by_commit/test.rs"]
mod workflow_actions_pinned_by_commit;
#[path = "../.oughta/rigs/workflows_use_no_retired_runners/test.rs"]
mod workflows_use_no_retired_runners;
#[path = "../.oughta/rigs/working_with_agents_guide_covers_roles/test.rs"]
mod working_with_agents_guide_covers_roles;
#[path = "../.oughta/rigs/yaml_decode_available/test.rs"]
mod yaml_decode_available;
