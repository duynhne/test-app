use std::process::Command;
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_loi"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn exports() {
    for (f, marker) in [("srt", " --> "), ("md", "# "), ("txt", "[Meeting]")] {
        let o = run(&["demo", f]);
        assert!(o.status.success());
        assert!(String::from_utf8(o.stdout).unwrap().contains(marker));
    }
}
#[test]
fn prompt_preview() {
    let o = run(&["prompt", "debug", "ECR", "no changes"]);
    assert!(o.status.success());
    assert!(String::from_utf8(o.stdout).unwrap().contains("no changes"));
}
#[test]
fn reject_unknown_arguments_without_echo() {
    for a in [
        vec!["demo", "secret"],
        vec!["prompt", "bad", "secret"],
        vec!["secret"],
    ] {
        let o = run(&a);
        assert!(!o.status.success());
        assert!(o.stdout.is_empty());
        assert!(!String::from_utf8(o.stderr).unwrap().contains("secret"));
    }
}
