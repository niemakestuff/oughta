load("shared:changed.star", "SOURCE", "changed")
load("shared:cargo_test.star", "TEST_RUN_CASES", "drill_tests", "run_rig_tests")

def cue(ctx: CueContext[str]) -> bool:
    return changed(ctx, SOURCE)

def probe(ctx: ProbeContext) -> Verdict:
    return run_rig_tests(
        ctx,
        unit_tests = [
            "a_doc_the_rig_reads_gives_no_note",
            "a_doc_the_rig_never_reads_gives_a_note",
            "a_doc_named_in_another_case_counts_on_every_file_system",
            "a_missing_doc_gives_no_note",
            "only_docs_count",
            "rig_sources_hold_the_rig_shared_files_it_names_and_loaded_rigs",
        ],
        unit_module = "named_docs",
    )

def main() -> Rig:
    return (
        Rig()
        .cue(cue)
        .probe(probe, timeout_in_ms = 900000)
        .drill_probe(drill_tests, cases = TEST_RUN_CASES)
    )
