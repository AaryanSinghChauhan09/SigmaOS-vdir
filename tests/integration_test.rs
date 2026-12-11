use sigmaos_vdir::list_dir;
use std::fs;

#[test]
fn lists_entries() {
    let dir = std::env::temp_dir().join(format!("sigvdir-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("b"), b"x").unwrap();
    fs::write(dir.join("a"), b"y").unwrap();
    let entries = list_dir(dir.to_str().unwrap()).unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].name, "a");
    assert_eq!(entries[1].name, "b");
    let _ = fs::remove_dir_all(&dir);
}
