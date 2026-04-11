// verifier-cli/tests/output_paths.rs

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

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

fn assert_file_exists(path: &Path)
{
    assert!(
        path.exists(),
        "expected file '{}' to exist",
        path.display()
    );
    assert!(
        path.is_file(),
        "expected '{}' to be a file",
        path.display()
    );
}

fn assert_file_missing(path: &Path)
{
    assert!(
        !path.exists(),
        "expected file '{}' to be absent",
        path.display()
    );
}

#[test]
fn no_out_flag_writes_to_stdout_and_does_not_create_default_report_file()
{
    let cwd = tempdir().expect("temp dir should be created");
    let fixture = fixture_path("verified_intact.jpg");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&fixture)
        .arg("--format")
        .arg("json")
        .assert()
        .success()
        .stdout(predicate::str::contains("VERIFIED_INTACT"));

    assert_file_missing(&cwd.path().join("calverify-results.json"));
    assert_file_missing(&cwd.path().join("calverify-results-1.json"));
}

#[test]
fn bare_out_flag_creates_default_report_in_current_directory()
{
    let cwd = tempdir().expect("temp dir should be created");
    let fixture = fixture_path("verified_intact.jpg");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&fixture)
        .arg("--format")
        .arg("json")
        .arg("--out")
        .assert()
        .success();

    assert_file_exists(&cwd.path().join("calverify-results.json"));
    assert_file_missing(&cwd.path().join("calverify-results-1.json"));
}

#[test]
fn repeated_bare_out_flag_auto_increments_default_report_name()
{
    let cwd = tempdir().expect("temp dir should be created");
    let fixture = fixture_path("verified_intact.jpg");

    let mut first = Command::cargo_bin("calverify").expect("binary 'calverify' should build");
    first
        .current_dir(cwd.path())
        .arg(&fixture)
        .arg("--format")
        .arg("json")
        .arg("--out")
        .assert()
        .success();

    let mut second = Command::cargo_bin("calverify").expect("binary 'calverify' should build");
    second
        .current_dir(cwd.path())
        .arg(&fixture)
        .arg("--format")
        .arg("json")
        .arg("--out")
        .assert()
        .success();

    assert_file_exists(&cwd.path().join("calverify-results.json"));
    assert_file_exists(&cwd.path().join("calverify-results-1.json"));
}

#[test]
fn out_existing_directory_creates_default_report_inside_directory()
{
    let cwd = tempdir().expect("temp dir should be created");
    let out_dir = cwd.path().join("reports");
    fs::create_dir_all(&out_dir).expect("reports directory should be created");

    let fixture = fixture_path("verified_intact.jpg");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&fixture)
        .arg("--format")
        .arg("jsonl")
        .arg("--out")
        .arg(&out_dir)
        .assert()
        .success();

    assert_file_exists(&out_dir.join("calverify-results.jsonl"));
}

#[test]
fn repeated_out_existing_directory_auto_increments_default_report_name()
{
    let cwd = tempdir().expect("temp dir should be created");
    let out_dir = cwd.path().join("reports");
    fs::create_dir_all(&out_dir).expect("reports directory should be created");

    let fixture = fixture_path("verified_intact.jpg");

    let mut first = Command::cargo_bin("calverify").expect("binary 'calverify' should build");
    first
        .current_dir(cwd.path())
        .arg(&fixture)
        .arg("--format")
        .arg("jsonl")
        .arg("--out")
        .arg(&out_dir)
        .assert()
        .success();

    let mut second = Command::cargo_bin("calverify").expect("binary 'calverify' should build");
    second
        .current_dir(cwd.path())
        .arg(&fixture)
        .arg("--format")
        .arg("jsonl")
        .arg("--out")
        .arg(&out_dir)
        .assert()
        .success();

    assert_file_exists(&out_dir.join("calverify-results.jsonl"));
    assert_file_exists(&out_dir.join("calverify-results-1.jsonl"));
}

#[test]
fn out_filename_stem_appends_extension()
{
    let cwd = tempdir().expect("temp dir should be created");
    let fixture = fixture_path("verified_intact.jpg");
    let out_stem = cwd.path().join("report");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&fixture)
        .arg("--format")
        .arg("human")
        .arg("--out")
        .arg(&out_stem)
        .assert()
        .success();

    assert_file_exists(&cwd.path().join("report.txt"));
}

#[test]
fn explicit_output_file_does_not_overwrite_existing_file()
{
    let cwd = tempdir().expect("temp dir should be created");
    let fixture = fixture_path("verified_intact.jpg");
    let out_file = cwd.path().join("report.jsonl");

    fs::write(&out_file, b"already here").expect("seed output file should be writable");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&fixture)
        .arg("--format")
        .arg("jsonl")
        .arg("--out")
        .arg(&out_file)
        .assert()
        .failure()
        .stderr(predicate::str::contains("already exists"));

    let contents = fs::read_to_string(&out_file).expect("seed file should still be readable");
    assert_eq!(contents, "already here");
}

#[test]
fn no_matching_files_does_not_create_report_file()
{
    let cwd = tempdir().expect("temp dir should be created");
    let empty_dir = cwd.path().join("empty");
    fs::create_dir_all(&empty_dir).expect("empty input directory should be created");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&empty_dir)
        .arg("--out")
        .assert()
        .failure()
        .stderr(predicate::str::contains("No matching files found."));

    assert_file_missing(&cwd.path().join("calverify-results.json"));
    assert_file_missing(&cwd.path().join("calverify-results-1.json"));
}