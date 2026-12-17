//! The drill gate of `oughta lock` (G25): a rig with a drill probe is locked only if every
//! drill case gets its expected kind. `lock` never runs the real probe.

use std::sync::{Arc, Mutex};

use crate::drift::Workspace;
use crate::rig::context::{ReadingEnv, StoreSlot};
use crate::rig::verdict::kind_name;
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
        DrillOutcome::Ran(Ok(mismatches)) => match mismatches.first() {
            None => Ok(()),
            Some((n, expected, got)) => Err(format!(
                "drill case {n} expected {}, got {}",
                kind_name(*expected),
                kind_name(*got)
            )),
        },
        DrillOutcome::Ran(Err(f)) => Err(format!(
            "its drill probe couldn't run: {}",
            match f {
                crate::rig::Failure::Timeout => "drill timeout".to_string(),
                other => other.message(),
            }
        )),
    }
}
