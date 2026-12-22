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
                checked_hash: h('b'),
                rig_hash: h('c'),
            },
        );
    }
    let text = lock.render();
    assert!(text.find("alpha").unwrap() < text.find("zeta").unwrap());
    assert_eq!(Lock::parse(&text).unwrap(), lock);
    assert_eq!(Lock::parse(&text).unwrap().render(), text);
    assert_eq!(
        Lock::parse("format_version: 2\noughts: {}\n").unwrap(),
        Lock::default()
    );
}

#[test]
fn names_yaml_reads_as_non_strings_quoted() {
    let mut lock = Lock::default();
    let quoted = [
        "0", "01", "0o1", "0x1", "1", "1_0", "1a", "1e1", "false", "null", "true",
    ];
    let plain = ["a1", "inf", "nan", "no", "nulls", "on", "true_", "yes"];
    for name in quoted.iter().chain(&plain) {
        lock.oughts.insert(
            (*name).into(),
            LockEntry {
                intent_hash: h('a'),
                checked_hash: h('b'),
                rig_hash: h('c'),
            },
        );
    }
    let text = lock.render();
    for name in quoted {
        assert!(
            text.contains(&format!("\n  \"{name}\":\n")),
            "{name}: {text}"
        );
    }
    for name in plain {
        assert!(text.contains(&format!("\n  {name}:\n")), "{name}: {text}");
    }
    assert_eq!(Lock::parse(&text).unwrap(), lock);
    assert_eq!(Lock::parse(&text).unwrap().render(), text);
}
