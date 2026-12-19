//! The native tests that decide oughts' verdicts. Each rig's tests live in its folder, inside the
//! hashing boundary: `.oughta/rigs/NAME/test.rs` is module `NAME` here, so its tests run as
//! `cargo test --test rigs -- --exact NAME::TEST`. This file only wires them in: a rig whose
//! module is missing runs no test, which fails it.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/mod.rs"]
mod helpers;

// Rigs, by name.
#[path = "../.oughta/rigs/build_errors_say_the_fix/test.rs"]
mod build_errors_say_the_fix;
#[path = "../.oughta/rigs/command_errors_are_values/test.rs"]
mod command_errors_are_values;
#[path = "../.oughta/rigs/command_output_stays_in_rig/test.rs"]
mod command_output_stays_in_rig;
#[path = "../.oughta/rigs/commands_found_through_path/test.rs"]
mod commands_found_through_path;
#[path = "../.oughta/rigs/commands_in_project_root_stdin_closed/test.rs"]
mod commands_in_project_root_stdin_closed;
#[path = "../.oughta/rigs/context_has_exactly_its_members/test.rs"]
mod context_has_exactly_its_members;
#[path = "../.oughta/rigs/contract_states_hashing_boundary/test.rs"]
mod contract_states_hashing_boundary;
#[path = "../.oughta/rigs/ctx_member_arguments_checked/test.rs"]
mod ctx_member_arguments_checked;
#[path = "../.oughta/rigs/cue_answers_with_bool/test.rs"]
mod cue_answers_with_bool;
#[path = "../.oughta/rigs/cue_required_unless_always/test.rs"]
mod cue_required_unless_always;
#[path = "../.oughta/rigs/current_time_is_local/test.rs"]
mod current_time_is_local;
#[path = "../.oughta/rigs/docs_examples_run/test.rs"]
mod docs_examples_run;
#[path = "../.oughta/rigs/dot_oughta_gitignore_nested/test.rs"]
mod dot_oughta_gitignore_nested;
#[path = "../.oughta/rigs/drill_case_wording/test.rs"]
mod drill_case_wording;
#[path = "../.oughta/rigs/drill_param_missing_wording/test.rs"]
mod drill_param_missing_wording;
#[path = "../.oughta/rigs/drill_probe_call_always_checked/test.rs"]
mod drill_probe_call_always_checked;
#[path = "../.oughta/rigs/empty_env_var_passed/test.rs"]
mod empty_env_var_passed;
#[path = "../.oughta/rigs/env_names_case_insensitive_on_windows/test.rs"]
mod env_names_case_insensitive_on_windows;
#[path = "../.oughta/rigs/error_only_from_failures/test.rs"]
mod error_only_from_failures;
#[path = "../.oughta/rigs/function_shape_wording/test.rs"]
mod function_shape_wording;
#[path = "../.oughta/rigs/g19_probe_output_not_in_git/test.rs"]
mod g19_probe_output_not_in_git;
#[path = "../.oughta/rigs/helper_functions_typed/test.rs"]
mod helper_functions_typed;
#[path = "../.oughta/rigs/json_module_available/test.rs"]
mod json_module_available;
#[path = "../.oughta/rigs/load_path_dot_prefix/test.rs"]
mod load_path_dot_prefix;
#[path = "../.oughta/rigs/load_paths_from_folder_roots/test.rs"]
mod load_paths_from_folder_roots;
#[path = "../.oughta/rigs/load_rig_name_wording/test.rs"]
mod load_rig_name_wording;
#[path = "../.oughta/rigs/lock_names_first_mismatch/test.rs"]
mod lock_names_first_mismatch;
#[path = "../.oughta/rigs/main_builds_the_rig/test.rs"]
mod main_builds_the_rig;
#[path = "../.oughta/rigs/minimal_environment_names_exact_on_unix/test.rs"]
mod minimal_environment_names_exact_on_unix;
#[path = "../.oughta/rigs/mismatch_kind_names/test.rs"]
mod mismatch_kind_names;
#[path = "../.oughta/rigs/more_values_print_readably/test.rs"]
mod more_values_print_readably;
#[path = "../.oughta/rigs/nested_functions_of_the_same_name_are_not_recursion/test.rs"]
mod nested_functions_of_the_same_name_are_not_recursion;
#[path = "../.oughta/rigs/nested_runs_of_other_projects_allowed/test.rs"]
mod nested_runs_of_other_projects_allowed;
#[path = "../.oughta/rigs/no_git_needed/test.rs"]
mod no_git_needed;
#[path = "../.oughta/rigs/optional_env_var_default/test.rs"]
mod optional_env_var_default;
#[path = "../.oughta/rigs/output_snapshots_pinned/test.rs"]
mod output_snapshots_pinned;
#[path = "../.oughta/rigs/parameter_names_decide_injection/test.rs"]
mod parameter_names_decide_injection;
#[path = "../.oughta/rigs/parameter_type_wording/test.rs"]
mod parameter_type_wording;
#[path = "../.oughta/rigs/previous_reading_under_current_hashes/test.rs"]
mod previous_reading_under_current_hashes;
#[path = "../.oughta/rigs/print_output_kept_with_reading/test.rs"]
mod print_output_kept_with_reading;
#[path = "../.oughta/rigs/probe_limit_starts_at_the_probe/test.rs"]
mod probe_limit_starts_at_the_probe;
#[path = "../.oughta/rigs/probe_required_with_positive_timeout/test.rs"]
mod probe_required_with_positive_timeout;
#[path = "../.oughta/rigs/probe_timeout_wording/test.rs"]
mod probe_timeout_wording;
#[path = "../.oughta/rigs/project_root_found_walking_up/test.rs"]
mod project_root_found_walking_up;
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
#[path = "../.oughta/rigs/rig_context_type_argument/test.rs"]
mod rig_context_type_argument;
#[path = "../.oughta/rigs/rig_create_ctx_for_rig_errors/test.rs"]
mod rig_create_ctx_for_rig_errors;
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
#[path = "../.oughta/rigs/rig_read_file_messages/test.rs"]
mod rig_read_file_messages;
#[path = "../.oughta/rigs/rig_recursion_error_names_function/test.rs"]
mod rig_recursion_error_names_function;
#[path = "../.oughta/rigs/rig_run_command_arguments_checked/test.rs"]
mod rig_run_command_arguments_checked;
#[path = "../.oughta/rigs/rig_run_command_as_verdict_reason/test.rs"]
mod rig_run_command_as_verdict_reason;
#[path = "../.oughta/rigs/rig_run_command_capped_by_function_limit/test.rs"]
mod rig_run_command_capped_by_function_limit;
#[path = "../.oughta/rigs/rig_star_missing_or_ignored_wording/test.rs"]
mod rig_star_missing_or_ignored_wording;
#[path = "../.oughta/rigs/rig_store_record_from_loaded_file/test.rs"]
mod rig_store_record_from_loaded_file;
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
#[path = "../.oughta/rigs/run_command_as_verdict_maps_results/test.rs"]
mod run_command_as_verdict_maps_results;
#[path = "../.oughta/rigs/run_command_as_verdict_silent_failure/test.rs"]
mod run_command_as_verdict_silent_failure;
#[path = "../.oughta/rigs/run_command_own_timeout/test.rs"]
mod run_command_own_timeout;
#[path = "../.oughta/rigs/run_command_timeout_stops_the_whole_tree/test.rs"]
mod run_command_timeout_stops_the_whole_tree;
#[path = "../.oughta/rigs/slow_cue_reason_says_the_fix/test.rs"]
mod slow_cue_reason_says_the_fix;
#[path = "../.oughta/rigs/standard_starlark_dialect/test.rs"]
mod standard_starlark_dialect;
#[path = "../.oughta/rigs/starlark_crate_pinned/test.rs"]
mod starlark_crate_pinned;
#[path = "../.oughta/rigs/state_stays_in_the_rig_folder/test.rs"]
mod state_stays_in_the_rig_folder;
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
#[path = "../.oughta/rigs/timeout_reason/test.rs"]
mod timeout_reason;
#[path = "../.oughta/rigs/types_required/test.rs"]
mod types_required;
#[path = "../.oughta/rigs/uncallable_verdicts_at_runtime/test.rs"]
mod uncallable_verdicts_at_runtime;
#[path = "../.oughta/rigs/unmatched_parameter_wording/test.rs"]
mod unmatched_parameter_wording;
#[path = "../.oughta/rigs/verdict_kind_comparison_at_runtime/test.rs"]
mod verdict_kind_comparison_at_runtime;
#[path = "../.oughta/rigs/verdicts_compare_by_kind/test.rs"]
mod verdicts_compare_by_kind;
