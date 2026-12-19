use super::*;

fn h(c: char) -> String {
    format!("sha256:{}", c.to_string().repeat(64))
}

#[test]
fn round_trip_is_sorted_and_stable() {
    let mut lock = Lock::default();
    for name in ["zeta", "alpha"] {
        lock.oughts.insert(
            name.into(),
            LockEntry {
                intent_hash: h('a'),
                when_hash: h('b'),
                rig_hash: h('c'),
            },
        );
    }
    let text = lock.render();
    assert!(text.find("alpha").unwrap() < text.find("zeta").unwrap());
    assert_eq!(Lock::parse(&text).unwrap(), lock);
    assert_eq!(Lock::parse(&text).unwrap().render(), text);
    assert_eq!(
        Lock::parse("version: 1\noughts: {}\n").unwrap(),
        Lock::default()
    );
}
