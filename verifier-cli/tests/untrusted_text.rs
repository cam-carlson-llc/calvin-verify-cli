// verifier-cli/tests/untrusted_text.rs
//
// Text from files and file names must stay in its place in the output.

use assert_cmd::Command;
use predicates::prelude::*;
use std::path::PathBuf;

fn calverify() -> Command
{
    Command::cargo_bin("calverify").expect("binary 'calverify' should build")
}

fn misleading_file() -> PathBuf
{
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../verifier-core/tests/media/hostile/misleading-text.jpg")
}

fn output_of(args: &[&str]) -> String
{
    let output = calverify().arg(misleading_file()).args(args).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn a_record_cannot_add_result_lines_to_a_report()
{
    let report = output_of(&["--verbose"]);

    assert!(report.contains("important-evidence.jpg"), "the title should still be shown");
    assert_eq!(report.lines().filter(|line| line.starts_with('✓')).count(), 1);
    assert!(!report.contains(['\u{1b}', '\u{9b}', '\u{202e}']));
}

#[test]
fn json_has_no_control_characters()
{
    let json = output_of(&["--format", "json"]);

    assert!(json.trim_end().chars().all(|c| !c.is_control()));
    assert!(serde_json::from_str::<serde_json::Value>(&json).is_ok());
}

#[test]
fn a_file_name_cannot_send_terminal_commands_through_an_error()
{
    calverify()
        .arg("missing\u{1b}[2J\n✓ photo.jpg")
        .assert()
        .code(66)
        .stderr(predicate::str::contains("missing\u{fffd}[2J\u{fffd}✓ photo.jpg"));
}
