use crate::helpers::cookbook::*;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn machine_recipe_reads_a_host() {
    let (d, r) = fresh("machine");
    let bin = d.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    // A stand-in for ssh, first on PATH: it saves its arguments and prints answer.txt.
    fake_program(&bin, "ssh");
    let path = std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    )))
    .unwrap();
    let path = path.to_str().unwrap();
    let host = "deploy@web1.example.com";
    let read = |name: &str, answer: &str| {
        std::fs::write(bin.join("answer.txt"), answer).unwrap();
        let (v, reason) = verdict(&r, name, &[("PATH", path), ("WEB_HOST", host)]);
        let arguments = std::fs::read_to_string(bin.join("arguments.txt")).unwrap();
        assert!(arguments.contains(host), "{arguments}");
        (v, reason)
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let listing = |hours_old: u64, size: u64| {
        format!(
            "{}.5 {size} /mnt/backup/db-old.tar.zst\n{}.5 {size} /mnt/backup/db.tar.zst\n",
            now - (hours_old + 24) * 3600,
            now - hours_old * 3600
        )
    };
    let (v, reason) = read("backups_fresh", &listing(1, 52428800));
    assert_eq!(v, "PASS", "{reason}");
    assert_eq!(
        read("backups_fresh", &listing(30, 52428800)),
        (
            "FAIL".to_string(),
            "newest backup /mnt/backup/db.tar.zst is 30 hours old (limit 26)".to_string()
        )
    );
    assert_eq!(
        read("backups_fresh", &listing(1, 0)),
        (
            "FAIL".to_string(),
            "newest backup /mnt/backup/db.tar.zst is empty".to_string()
        )
    );
    let df = |data: &str| {
        format!(
            "Filesystem     1024-blocks      Used Available Capacity Mounted on\n/dev/sda1         41152736  30000000   9038944      77% /\n/dev/sdb1        103081248  {data}      98% /var/lib/data\n"
        )
    };
    let (v, reason) = read("disk_has_room", &df("60000000  40000000"));
    assert_eq!(v, "PASS", "{reason}");
    assert_eq!(
        read("disk_has_room", &df("95000000   2838000")),
        (
            "FAIL".to_string(),
            "/var/lib/data has 2% free (minimum 15%)".to_string()
        )
    );
}
