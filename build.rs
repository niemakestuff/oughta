fn main() {
    // `docs/` is embedded with include_dir: rebuild when any of it changes.
    println!("cargo:rerun-if-changed=docs");
}
