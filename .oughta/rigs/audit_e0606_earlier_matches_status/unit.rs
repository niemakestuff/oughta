use super::*;

#[test]
fn audit_ids() {
    assert!(is_audit_id("20261217T084700Z-k3f9"));
    for bad in [
        "20261217T084700Z-K3F9",
        "20261217T084700Z-k3f",
        "20261217T084700Z-k3f9x",
        "20261217T084700-k3f9",
        "2026121xT084700Z-k3f9",
        "20261217T084700Z_k3f9",
    ] {
        assert!(!is_audit_id(bad), "{bad}");
    }
    assert!(is_reference("20261217T084700Z-k3f9#12"));
    for bad in [
        "20261217T084700Z-k3f9",
        "20261217T084700Z-k3f9#",
        "x#1",
        "20261217T084700Z-k3f9#a",
    ] {
        assert!(!is_reference(bad), "{bad}");
    }
}
