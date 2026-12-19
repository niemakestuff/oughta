use crate::common;
use common::oughta;

#[test]
fn contract_states_the_hashing_boundary() {
    let dir = tempfile::tempdir().unwrap();
    let out = oughta(dir.path())
        .args(["help", "contract"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    let boundary = "`oughta` hashes your rig folder, all of `.oughta/shared/` and the folders of rigs you load (files not ignored by `.gitignore`), nothing else. Loading a file outside them makes your ought `BROKEN`. If your rig depends on anything outside them (packages, toolchains, system tools), pin it in a file inside them (a lockfile, `rust-toolchain.toml`, `flake.lock`, a digest-pinned `Dockerfile`) and run through that pin. Unpinned dependencies are not protected: changes to them will not show as drift.";
    assert!(text.contains(boundary), "{text}");
}
