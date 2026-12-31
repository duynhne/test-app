use std::process::Command;
#[test]
fn invalid_input_is_rejected() {
    let o = Command::new(env!("CARGO_BIN_EXE_loi-transcribe"))
        .args(["secret"])
        .output()
        .unwrap();
    assert!(!o.status.success());
    assert!(o.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&o.stderr).contains("secret"));
}
