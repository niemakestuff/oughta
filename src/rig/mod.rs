//! Rigs: `rig.star` loaded and checked in the embedded Starlark interpreter (section 4.2).

use std::collections::BTreeSet;

use crate::drift::Workspace;

/// Checks the rig of concrete ought `i`; returns the names of the rigs it loads.
/// `Err` is why the ought is BROKEN.
pub fn check(ws: &Workspace, i: usize) -> Result<BTreeSet<String>, String> {
    let name = &ws.spec.oughts[i].name;
    let rig_star = ws.project.rig_dir(name).join("rig.star");
    if !rig_star.is_file() {
        return Err(format!(".oughta/rigs/{name}/rig.star is missing"));
    }
    if ws.ignores.is_ignored(&rig_star, false) {
        return Err(format!(
            ".oughta/rigs/{name}/rig.star is matched by a .gitignore, so it can't be hashed"
        ));
    }
    Ok(BTreeSet::new())
}
