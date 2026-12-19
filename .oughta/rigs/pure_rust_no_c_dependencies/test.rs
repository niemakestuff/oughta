use crate::common;
use crate::helpers::architecture::*;
use common::file;

#[test]
fn pure_rust_no_c_dependencies() {
    let packages = locked_packages();
    let manifest = file("Cargo.toml");
    let mut problems = Vec::new();
    for (name, dependencies) in &packages {
        if name.ends_with("-sys") && !PURE_SYS.contains(&name.as_str()) {
            problems.push(format!("{name} wraps a C library"));
        }
        let builds_c = ["cc", "cmake", "pkg-config", "bindgen", "vcpkg", "nasm-rs"]
            .iter()
            .any(|helper| dependencies.contains(*helper));
        if builds_c {
            match MADE_PURE.iter().find(|(crate_name, _)| crate_name == name) {
                Some((_, line)) if manifest.contains(line) => {}
                _ => problems.push(format!("{name} builds C or assembly")),
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
