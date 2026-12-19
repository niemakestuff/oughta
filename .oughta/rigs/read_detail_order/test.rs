use crate::common;
use crate::helpers::rig_checks::*;
use common::{oughta, setup, write};

#[test]
fn read_detail_order() {
    let rig = format!(
        "def due(ctx: CueContext) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_cue(due).set_probe(probe)\n"
    );
    let dir = setup("hourly", &rig);
    let p = dir.path();
    write(p, ".oughta/rigs/x/rig.star", &format!("{rig}# changed\n"));
    let out = oughta(p)
        .args(["run", "x", "--drift", "MODIFIED", "-v"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let line = text.lines().next().unwrap();
    let detail = line.strip_prefix("✓ PASS     x  ").expect(line);
    let parts: Vec<&str> = detail.split(" · ").collect();
    assert_eq!(parts.len(), 3, "{line}");
    let time = parts[0].strip_suffix('s').unwrap();
    assert!(time.split_once('.').is_some_and(|(a, b)| {
        a.parse::<u64>().is_ok() && b.len() == 1 && b.parse::<u8>().is_ok()
    }));
    let cue = parts[1]
        .strip_prefix("cue ")
        .and_then(|c| c.strip_suffix("ms"))
        .expect(line);
    assert!(cue.parse::<u64>().is_ok(), "{line}");
    assert_eq!(parts[2], "drift MODIFIED", "{line}");
}
