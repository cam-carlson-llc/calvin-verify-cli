// verifier-cli/tests/trust_list.rs

use assert_cmd::Command;
use predicates::prelude::*;
use std::path::PathBuf;

fn media(name: &str) -> PathBuf
{
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../verifier-core/tests/media").join(name)
}

fn calverify(file: &str, trust_list: &str) -> Command
{
    let mut command = Command::cargo_bin("calverify").expect("binary 'calverify' should build");
    command.arg(media(file)).arg("--trust-list").arg(media("trust_list").join(trust_list));
    command
}

#[test]
fn text_says_whether_the_signer_is_on_the_list()
{
    for detail in [&["--format", "human"][..], &["--verbose"]]
    {
        calverify("signed.jpg", "test-root.pem").args(detail)
            .assert()
            .code(0)
            .stdout(predicate::str::contains("Your trust list: The signer is on your list"))
            .stdout(predicate::str::contains("Credential recognition").not());

        calverify("signed.jpg", "misissued-root.pem").args(detail)
            .assert()
            .code(0)
            .stdout(predicate::str::contains("Your trust list: The signer is not on your list"));
    }
}

#[test]
fn a_batch_shows_the_list_result_for_each_signed_file()
{
    let output = calverify("signed.jpg", "test-root.pem")
        .args([media("trust_list/misissued.jpg"), media("unsigned.jpg")])
        .args(["--format", "human"])
        .output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();

    assert_eq!(text.matches("The signer is on your list").count(), 1);
    assert_eq!(text.matches("The signer is not on your list").count(), 1);
}

#[test]
fn json_reports_the_match_as_credential_recognition()
{
    for (trust_list, expected) in [("test-root.pem", "recognized"), ("misissued-root.pem", "not_accepted")]
    {
        let output = calverify("signed.jpg", trust_list).args(["--format", "jsonl"]).output().unwrap();
        let record: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();

        assert_eq!(record["validation"]["credential"], expected);
        assert_eq!(record["status"], "VERIFIED_INTACT");
    }
}

#[test]
fn a_list_that_cannot_be_used_stops_the_run()
{
    calverify("signed.jpg", "missing.pem").assert().code(66).stdout("").stderr(predicate::str::contains("missing.pem"));

    calverify("signed.jpg", "misissued.jpg")
        .assert()
        .code(64)
        .stdout("")
        .stderr(predicate::str::contains("invalid trust list"));
}
