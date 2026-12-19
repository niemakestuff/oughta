fn main() {
    // `docs/` is embedded with include_dir: rebuild when any of it changes.
    println!("cargo:rerun-if-changed=docs");
    // Unit tests that decide oughts' verdicts live in their rig folders, declared in src/ under
    // `cfg(rigs)`. The published package has no `.oughta/`: there they're left out.
    println!("cargo:rustc-check-cfg=cfg(rigs)");
    if std::path::Path::new(".oughta/rigs").is_dir() {
        println!("cargo:rustc-cfg=rigs");
    }
}
