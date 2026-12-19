use super::*;

#[test]
fn interrupt_reaps_only_adopted_orphans() {
    // (pid, parent pid) of processes seen in /proc. oughta is 10; 20 and 21 are commands a
    // worker is still waiting for, so only its own wait may reap them.
    let seen = [(20, 10), (21, 10), (30, 10), (31, 10), (40, 99)];
    assert_eq!(adoptees(&seen, 10, &[20, 21]), [30, 31]);
    assert_eq!(adoptees(&seen, 10, &[]), [20, 21, 30, 31]);
    assert_eq!(adoptees(&seen, 99, &[40]), Vec::<i32>::new());
}
