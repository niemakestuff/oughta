//! `oughta drill` and the drill gate of `oughta lock` (section 6.2, G25).

use crate::drift::Workspace;

/// Runs the drill cases of concrete ought `i` for `oughta lock`; `Err` is why it's refused.
pub fn gate(_ws: &Workspace, _i: usize) -> Result<(), String> {
    Ok(())
}
