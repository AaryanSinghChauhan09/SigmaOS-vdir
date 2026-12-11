use sigmaos_vdir::{parse_args_mode, run_prog, LsMode};
use std::fs;

#[test]
fn arrange_act_assert_long_format() {
    // Arrange
    let dir = std::env::temp_dir().join(format!("sigvdir-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("b"), b"xyz").unwrap();
    fs::write(dir.join("a"), b"y").unwrap();
    let path = dir.to_str().unwrap().to_string();
    let args = vec![path.clone()];

    // Act
    let (opts, files) = parse_args_mode(LsMode::Vdir, &args).unwrap();
    let (out, _, code) = run_prog("vdir", &files, &opts);

    // Assert
    assert_eq!(code, 0);
    assert!(out.starts_with("total "));
    assert!(out.contains(" a\n"));
    assert!(out.contains(" b\n"));
    let _ = fs::remove_dir_all(&dir);
}
