use std::io::Write;
use std::process::{Command, Output, Stdio};
fn execute(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_bench-queue"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}
#[test]
fn replay_sample() {
    let jobs = include_bytes!("../examples/repairs.tsv");
    let sweep = execute(&["sweep", "5", "10"], jobs);
    assert!(sweep.status.success());
    assert_eq!(sweep.stdout, include_bytes!("../examples/staffing.tsv"));
    let plan = execute(&["plan", "3", "deadline"], jobs);
    assert!(plan.status.success());
    assert_eq!(plan.stdout, include_bytes!("../examples/assignments.tsv"));
}
#[test]
fn reject_invalid_scenarios() {
    for args in [
        ["sweep", "65", "0"],
        ["plan", "0", "fifo"],
        ["plan", "2", "urgent"],
    ] {
        let bad = execute(&args, b"id 0 1 1");
        assert_eq!(bad.status.code(), Some(2));
        assert!(bad.stdout.is_empty());
    }
}
#[test]
fn reject_duplicate_ticket_with_line_number() {
    let bad = execute(
        &["plan", "2", "fifo"],
        b"# lunch rush\nseat 0 2 4\nseat 1 1 5",
    );
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8(bad.stderr)
        .unwrap()
        .contains("line 3: repeated ticket"));
}
