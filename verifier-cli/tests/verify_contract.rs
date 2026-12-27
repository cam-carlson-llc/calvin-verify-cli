use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;
use std::path::PathBuf;

fn fixture_path(rel: &str) -> PathBuf
{
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(".local")
        .join("fixtures")
        .join("c2pa")
        .join("verification_states")
        .join(rel)
}

fn run_json_for_input(
    path: &PathBuf,
    extra_args: &[&str],
    expected_code: i32,
) -> Vec<Value>
{
    let mut cmd = Command::cargo_bin("calverify").unwrap();

    cmd.arg(path)
        .arg("--format")
        .arg("json");

    for arg in extra_args
    {
        cmd.arg(arg);
    }

    let assert = cmd.assert().code(expected_code);

    let output = assert.get_output().stdout.clone();

    serde_json::from_slice::<Vec<Value>>(&output).unwrap()
}

fn single_record(
    path: &PathBuf,
    extra_args: &[&str],
    expected_code: i32,
) -> Value
{
    let records = run_json_for_input(path, extra_args, expected_code);
    assert_eq!(records.len(), 1, "expected exactly one output record");
    records.into_iter().next().unwrap()
}

#[test]
fn verified_intact_fixture_matches_expected_status()
{
    let path = fixture_path("verified_intact.jpg");
    let record = single_record(&path, &[], 0);

    assert_eq!(record["schema_version"], "1.2");
    assert_eq!(record["status"], "VERIFIED_INTACT");
    assert!(record["reason"].is_null());
    assert_eq!(record["media_type"], "image/jpeg");
    assert!(record["manifest_json"].is_string());
    assert!(record["path"].as_str().unwrap().ends_with("verified_intact.jpg"));

    let checks = record["checks"].as_array().expect("checks must be an array");
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0]["type"], "c2pa_integrity");
    assert_eq!(checks[0]["result"], "pass");

    assert_eq!(record["warnings"], Value::Array(vec![]));
    assert!(record["signer"].is_object());
    assert!(record["certificates"]["chain"][0]["subject"].is_string());
    assert!(record["assertions"].is_array());
    assert!(record["validation"]["evidence"].is_array());
    assert_eq!(record["history"][0]["relationship"], "current");
}

#[test]
fn unsigned_fixture_matches_expected_status_and_reason()
{
    let path = fixture_path("unsigned.jpg");
    let record = single_record(&path, &[], 0);

    assert_eq!(record["status"], "UNSIGNED");
    assert_eq!(record["reason"], "C2PA_NO_MANIFEST");
    assert!(record["manifest_json"].is_null());
    assert!(record["signer"].is_null());
    assert!(record["validation"].is_null());
    assert_eq!(record["history"], Value::Array(vec![]));

    let checks = record["checks"].as_array().expect("checks must be an array");
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0]["result"], "fail");
}

#[test]
fn tampered_fixture_matches_expected_status()
{
    let path = fixture_path("tampered.jpg");
    let record = single_record(&path, &[], 2);

    assert_eq!(record["status"], "TAMPERED");
    assert!(record["reason"].is_null());
    assert!(record["manifest_json"].is_string());

    let checks = record["checks"].as_array().expect("checks must be an array");
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0]["result"], "fail");
}

#[test]
fn truncated_fixture_matches_expected_status_and_reason()
{
    let path = fixture_path("truncated.jpg");
    let record = single_record(&path, &[], 1);

    assert_eq!(record["status"], "UNVERIFIABLE");
    assert_eq!(record["reason"], "C2PA_PARSE_ERROR");
    assert!(record["manifest_json"].is_null());

    let checks = record["checks"].as_array().expect("checks must be an array");
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0]["result"], "warn");
}

#[test]
fn no_manifest_flag_strips_manifest_json_for_verified_file()
{
    let path = fixture_path("verified_intact.jpg");
    let record = single_record(&path, &["--no-manifest"], 0);

    assert_eq!(record["status"], "VERIFIED_INTACT");
    assert!(record["manifest_json"].is_null());

    // Derived context is computed before the report is stripped.
    assert!(record["validation"].is_object());
    assert!(record["assertions"].is_array());
}

#[test]
fn no_assertions_flag_strips_only_assertions()
{
    let path = fixture_path("verified_intact.jpg");
    let record = single_record(&path, &["--no-assertions"], 0);

    assert!(record["assertions"].is_null());
    assert!(record["manifest_json"].is_string());
    assert!(record["signer"].is_object());
}

#[test]
fn no_certificates_flag_strips_only_certificates()
{
    let path = fixture_path("verified_intact.jpg");
    let record = single_record(&path, &["--no-certificates"], 0);

    assert!(record["certificates"].is_null());
    assert!(record["signer"].is_object());
    assert!(record["validation"].is_object());
}

/// `unsigned.jpg` with XMP metadata that points to a record stored online.
fn file_with_linked_record(dir: &std::path::Path) -> PathBuf
{
    let xmp = concat!(
        "http://ns.adobe.com/xap/1.0/\0",
        r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">"#,
        r#"<rdf:Description rdf:about="" xmlns:dcterms="http://purl.org/dc/terms/" "#,
        r#"dcterms:provenance="https://example.com/record.c2pa"/></rdf:RDF></x:xmpmeta>"#,
    );
    let segment_length = u16::try_from(xmp.len() + 2).unwrap().to_be_bytes();
    let unsigned = std::fs::read(fixture_path("unsigned.jpg")).unwrap();
    let (start_of_image, rest) = unsigned.split_at(2);

    let path = dir.join("linked.jpg");
    std::fs::write(&path, [start_of_image, &[0xFF, 0xE1], &segment_length, xmp.as_bytes(), rest].concat()).unwrap();
    path
}

#[test]
fn linked_record_is_reported_as_remote_not_unreadable()
{
    let dir = tempfile::tempdir().unwrap();
    let record = single_record(&file_with_linked_record(dir.path()), &[], 1);

    assert_eq!(record["status"], "UNVERIFIABLE");
    assert_eq!(record["reason"], "C2PA_REMOTE_MANIFEST");
}

#[test]
fn repeated_runs_are_identical()
{
    let run = || Command::cargo_bin("calverify").unwrap().arg(fixture_path("verified_intact.jpg")).output().unwrap().stdout;
    let first = run();

    for _ in 0..5
    {
        assert_eq!(run(), first);
    }
}

#[test]
fn unsupported_file_is_reported_when_named_and_skipped_in_a_directory()
{
    let dir = tempfile::tempdir().unwrap();
    let notes = dir.path().join("notes.txt");
    std::fs::write(&notes, b"not an image").unwrap();

    assert_eq!(single_record(&notes, &[], 1)["status"], "UNSUPPORTED");

    Command::cargo_bin("calverify")
        .unwrap()
        .arg(dir.path())
        .assert()
        .code(66)
        .stderr(predicate::str::contains("No matching files found."));
}
