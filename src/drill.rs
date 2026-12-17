//! The drill gate of `oughta lock` (G25): a rig with a drill probe is locked only if every
//! drill case gets its expected kind. `lock` never runs the real probe.

use std::sync::{Arc, Mutex};

use crate::drift::Workspace;
use crate::rig::context::{ReadingEnv, StoreSlot};
use crate::rig::{DrillOutcome, Invocation};

/// Runs the drill cases of concrete ought `i`; `Err` is why it's refused.
pub fn gate(ws: &Workspace, i: usize, env: &Arc<ReadingEnv>) -> Result<(), String> {
    let inv = Invocation {
        ws,
        i,
        env: env.clone(),
        previous: None,
        store: Arc::new(Mutex::new(StoreSlot::default())),
    };
    match inv.drill() {
        DrillOutcome::NoDrillProbe => Ok(()),
        DrillOutcome::Ran(Ok(mismatches), _) => match mismatches.first() {
            None => Ok(()),
            Some(m) => Err(format!("drill {}", m.describe().replacen(':', "", 1))),
        },
        DrillOutcome::Ran(Err(f), _) => Err(format!(
            "its drill probe couldn't run: {}",
            match f {
                crate::rig::Failure::Timeout => "drill timeout".to_string(),
                other => other.message(),
            }
        )),
    }
}
