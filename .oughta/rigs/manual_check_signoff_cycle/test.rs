use crate::helpers::cookbook::*;
use std::path::Path;

#[test]
fn manual_check_signoff_cycle() {
    let (_d, r) = fresh("manual_check");
    git(&r, &["init", "-q"]);
    git(&r, &["add", "-A"]);
    git(&r, &["commit", "-q", "-m", "recipe"]);
    // The cue runs git three times within its 1 second, which a loaded machine can miss.
    let run = |r: &Path| verdict(r, "onboarding_reviewed", &[]);
    let (v, reason) = run(&r);
    assert_eq!(v, "PASS", "{reason}");
    // An uncommitted change to the code hasn't been reviewed.
    let steps = r.join("src/onboarding/steps.txt");
    let text = std::fs::read_to_string(&steps).unwrap();
    std::fs::write(&steps, text.clone() + "a new step\n").unwrap();
    let (v, reason) = run(&r);
    assert_eq!(v, "FAIL", "{reason}");
    assert!(
        reason.starts_with("src/onboarding has uncommitted changes since the sign-off: ")
            && reason.ends_with("src/onboarding/steps.txt"),
        "{reason}"
    );
    // Committed, it needs a new sign-off; a later sign-off commit passes.
    git(&r, &["commit", "-q", "-a", "-m", "change the flow"]);
    assert_eq!(
        run(&r),
        (
            "FAIL".to_string(),
            "src/onboarding changed after Ana Silva signed off on 2026-12-01: a person needs to review it again".to_string()
        )
    );
    let signoff = r.join("reviews/onboarding.md");
    let review = std::fs::read_to_string(&signoff).unwrap();
    std::fs::write(&signoff, review.replace("2026-12-01", "2026-12-15")).unwrap();
    git(&r, &["commit", "-q", "-a", "-m", "review the flow"]);
    assert_eq!(run(&r).0, "PASS");
    // A sign-off committed together with the code change counts as after it.
    std::fs::write(&steps, text + "another step\n").unwrap();
    std::fs::write(&signoff, review.replace("2026-12-01", "2026-12-16")).unwrap();
    git(
        &r,
        &["commit", "-q", "-a", "-m", "change and review the flow"],
    );
    assert_eq!(run(&r).0, "PASS");
}
