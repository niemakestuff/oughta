//! The native tests that decide oughts' verdicts. Each rig's tests live in its folder, inside the
//! hashing boundary: `.oughta/rigs/NAME/test.rs` is module `NAME` here, so its tests run as
//! `cargo test --test rigs -- --exact NAME::TEST`. This file only wires them in: a rig whose
//! module is missing runs no test, which fails it.

#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/mod.rs"]
mod helpers;

// Rigs, by name.
#[path = "../.oughta/rigs/abstract_oughts_have_no_drift/test.rs"]
mod abstract_oughts_have_no_drift;
#[path = "../.oughta/rigs/abstract_verdict_order/test.rs"]
mod abstract_verdict_order;
#[path = "../.oughta/rigs/broken_lists_every_invalid_rig/test.rs"]
mod broken_lists_every_invalid_rig;
#[path = "../.oughta/rigs/broken_reason_for_a_missing_rig_folder/test.rs"]
mod broken_reason_for_a_missing_rig_folder;
#[path = "../.oughta/rigs/broken_reason_for_a_symlink/test.rs"]
mod broken_reason_for_a_symlink;
#[path = "../.oughta/rigs/concrete_has_when_abstract_has_children/test.rs"]
mod concrete_has_when_abstract_has_children;
#[path = "../.oughta/rigs/dangling_links_that_hold_no_oughts_ignored/test.rs"]
mod dangling_links_that_hold_no_oughts_ignored;
#[path = "../.oughta/rigs/dangling_lock_link_refused/test.rs"]
mod dangling_lock_link_refused;
#[path = "../.oughta/rigs/dangling_oughts_link_refused/test.rs"]
mod dangling_oughts_link_refused;
#[path = "../.oughta/rigs/derived_verdict_wip_when_nothing_counts/test.rs"]
mod derived_verdict_wip_when_nothing_counts;
#[path = "../.oughta/rigs/docs_examples_run/test.rs"]
mod docs_examples_run;
#[path = "../.oughta/rigs/docs_show_the_reference_example/test.rs"]
mod docs_show_the_reference_example;
#[path = "../.oughta/rigs/dot_oughta_gitignore_nested/test.rs"]
mod dot_oughta_gitignore_nested;
#[path = "../.oughta/rigs/dot_yaml_file_name/test.rs"]
mod dot_yaml_file_name;
#[path = "../.oughta/rigs/drift_codes_in_run_json/test.rs"]
mod drift_codes_in_run_json;
#[path = "../.oughta/rigs/drift_precedence/test.rs"]
mod drift_precedence;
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
#[path = "../.oughta/rigs/e0702_state_must_be_ignored/test.rs"]
mod e0702_state_must_be_ignored;
#[path = "../.oughta/rigs/e0703_lock_interrupted_writes_nothing/test.rs"]
mod e0703_lock_interrupted_writes_nothing;
#[path = "../.oughta/rigs/entries_in_byte_order/test.rs"]
mod entries_in_byte_order;
#[path = "../.oughta/rigs/field_values_checked/test.rs"]
mod field_values_checked;
#[path = "../.oughta/rigs/files_and_directories_are_oughts/test.rs"]
mod files_and_directories_are_oughts;
#[path = "../.oughta/rigs/forgotten_rename_keeps_the_orphan_folder/test.rs"]
mod forgotten_rename_keeps_the_orphan_folder;
#[path = "../.oughta/rigs/g19_probe_output_not_in_git/test.rs"]
mod g19_probe_output_not_in_git;
#[path = "../.oughta/rigs/g27_links_checked_out_as_files_refused/test.rs"]
mod g27_links_checked_out_as_files_refused;
#[path = "../.oughta/rigs/help_spec_teaches_checkable_intents/test.rs"]
mod help_spec_teaches_checkable_intents;
#[path = "../.oughta/rigs/history_grouped_by_ought/test.rs"]
mod history_grouped_by_ought;
#[path = "../.oughta/rigs/history_json_lists_readings_oldest_first/test.rs"]
mod history_json_lists_readings_oldest_first;
#[path = "../.oughta/rigs/history_n_is_at_least_one/test.rs"]
mod history_n_is_at_least_one;
#[path = "../.oughta/rigs/history_no_readings_yet/test.rs"]
mod history_no_readings_yet;
#[path = "../.oughta/rigs/history_reading_lines/test.rs"]
mod history_reading_lines;
#[path = "../.oughta/rigs/history_reads_unknown_fields/test.rs"]
mod history_reads_unknown_fields;
#[path = "../.oughta/rigs/history_stats_format/test.rs"]
mod history_stats_format;
#[path = "../.oughta/rigs/history_stats_median_and_skips/test.rs"]
mod history_stats_median_and_skips;
#[path = "../.oughta/rigs/history_unknown_verdict_shown_as_error/test.rs"]
mod history_unknown_verdict_shown_as_error;
#[path = "../.oughta/rigs/history_unreadable_line_warning/test.rs"]
mod history_unreadable_line_warning;
#[path = "../.oughta/rigs/identity_is_the_name/test.rs"]
mod identity_is_the_name;
#[path = "../.oughta/rigs/is_running_missing_path/test.rs"]
mod is_running_missing_path;
#[path = "../.oughta/rigs/lock_conflict_checked_first/test.rs"]
mod lock_conflict_checked_first;
#[path = "../.oughta/rigs/lock_keeps_entries_of_untargeted_oughts/test.rs"]
mod lock_keeps_entries_of_untargeted_oughts;
#[path = "../.oughta/rigs/lock_line_only_for_changed_entries/test.rs"]
mod lock_line_only_for_changed_entries;
#[path = "../.oughta/rigs/lock_nothing_to_lock/test.rs"]
mod lock_nothing_to_lock;
#[path = "../.oughta/rigs/lock_refusal_lines/test.rs"]
mod lock_refusal_lines;
#[path = "../.oughta/rigs/lock_refused_keeps_old_entry/test.rs"]
mod lock_refused_keeps_old_entry;
#[path = "../.oughta/rigs/lock_refuses_boundary_change_during_drill/test.rs"]
mod lock_refuses_boundary_change_during_drill;
#[path = "../.oughta/rigs/lock_reruns_drill_cases/test.rs"]
mod lock_reruns_drill_cases;
#[path = "../.oughta/rigs/lock_rewritten_in_its_layout/test.rs"]
mod lock_rewritten_in_its_layout;
#[path = "../.oughta/rigs/lock_summary_entry_format/test.rs"]
mod lock_summary_entry_format;
#[path = "../.oughta/rigs/lock_unlocked_wip_line/test.rs"]
mod lock_unlocked_wip_line;
#[path = "../.oughta/rigs/miscased_rig_folder_is_broken/test.rs"]
mod miscased_rig_folder_is_broken;
#[path = "../.oughta/rigs/modified_accepted_by_lock/test.rs"]
mod modified_accepted_by_lock;
#[path = "../.oughta/rigs/names_are_safe_rig_folders/test.rs"]
mod names_are_safe_rig_folders;
#[path = "../.oughta/rigs/no_git_needed/test.rs"]
mod no_git_needed;
#[path = "../.oughta/rigs/one_yaml_document/test.rs"]
mod one_yaml_document;
#[path = "../.oughta/rigs/only_ok_read_by_default/test.rs"]
mod only_ok_read_by_default;
#[path = "../.oughta/rigs/only_three_fields/test.rs"]
mod only_three_fields;
#[path = "../.oughta/rigs/only_yaml_files_are_read/test.rs"]
mod only_yaml_files_are_read;
#[path = "../.oughta/rigs/orphans_sorted_and_found_by_folder/test.rs"]
mod orphans_sorted_and_found_by_folder;
#[path = "../.oughta/rigs/ought_lock_holds_the_run_pid/test.rs"]
mod ought_lock_holds_the_run_pid;
#[path = "../.oughta/rigs/oughts_file_refused/test.rs"]
mod oughts_file_refused;
#[path = "../.oughta/rigs/output_in_tree_order/test.rs"]
mod output_in_tree_order;
#[path = "../.oughta/rigs/output_snapshots_pinned/test.rs"]
mod output_snapshots_pinned;
#[path = "../.oughta/rigs/project_root_found_walking_up/test.rs"]
mod project_root_found_walking_up;
#[path = "../.oughta/rigs/reference_example_loads/test.rs"]
mod reference_example_loads;
#[path = "../.oughta/rigs/reference_example_shape/test.rs"]
mod reference_example_shape;
#[path = "../.oughta/rigs/rename_with_folder_keeps_history/test.rs"]
mod rename_with_folder_keeps_history;
#[path = "../.oughta/rigs/reserved_names_exact/test.rs"]
mod reserved_names_exact;
#[path = "../.oughta/rigs/skip_before_first_reading/test.rs"]
mod skip_before_first_reading;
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
#[path = "../.oughta/rigs/spec_e0302_yml_anywhere/test.rs"]
mod spec_e0302_yml_anywhere;
#[path = "../.oughta/rigs/spec_e0303_not_a_field/test.rs"]
mod spec_e0303_not_a_field;
#[path = "../.oughta/rigs/spec_e0304_intent/test.rs"]
mod spec_e0304_intent;
#[path = "../.oughta/rigs/spec_e0305_when/test.rs"]
mod spec_e0305_when;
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
#[path = "../.oughta/rigs/spec_lock_e0502_plain_messages/test.rs"]
mod spec_lock_e0502_plain_messages;
#[path = "../.oughta/rigs/spec_lock_missing_is_empty/test.rs"]
mod spec_lock_missing_is_empty;
#[path = "../.oughta/rigs/spec_lock_written_atomically/test.rs"]
mod spec_lock_written_atomically;
#[path = "../.oughta/rigs/spec_other_files_ignored/test.rs"]
mod spec_other_files_ignored;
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
#[path = "../.oughta/rigs/state_json_files_format/test.rs"]
mod state_json_files_format;
#[path = "../.oughta/rigs/state_of_each_rig_must_be_ignored/test.rs"]
mod state_of_each_rig_must_be_ignored;
#[path = "../.oughta/rigs/state_stays_in_the_rig_folder/test.rs"]
mod state_stays_in_the_rig_folder;
#[path = "../.oughta/rigs/state_unknown_field_is_damaged/test.rs"]
mod state_unknown_field_is_damaged;
#[path = "../.oughta/rigs/status_and_history_change_no_files/test.rs"]
mod status_and_history_change_no_files;
#[path = "../.oughta/rigs/status_depth_from_the_root/test.rs"]
mod status_depth_from_the_root;
#[path = "../.oughta/rigs/status_depth_with_drift/test.rs"]
mod status_depth_with_drift;
#[path = "../.oughta/rigs/status_drift_details/test.rs"]
mod status_drift_details;
#[path = "../.oughta/rigs/status_json_prose_normalized/test.rs"]
mod status_json_prose_normalized;
#[path = "../.oughta/rigs/status_nothing_to_show/test.rs"]
mod status_nothing_to_show;
#[path = "../.oughta/rigs/status_orphans_need_no_targets/test.rs"]
mod status_orphans_need_no_targets;
#[path = "../.oughta/rigs/status_target_views/test.rs"]
mod status_target_views;
#[path = "../.oughta/rigs/status_unread_ok_ought/test.rs"]
mod status_unread_ok_ought;
#[path = "../.oughta/rigs/status_verbose_prose_normalized/test.rs"]
mod status_verbose_prose_normalized;
#[path = "../.oughta/rigs/status_wip_details/test.rs"]
mod status_wip_details;
#[path = "../.oughta/rigs/wip_never_read/test.rs"]
mod wip_never_read;
#[path = "../.oughta/rigs/wip_reaches_down/test.rs"]
mod wip_reaches_down;
