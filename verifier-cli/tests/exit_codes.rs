// verifier-cli/tests/exit_codes.rs

use assert_cmd::Command;
use std::fs;
use std::path::PathBuf;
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

fn copy_fixture(src_name: &str, dest_dir: &std::path::Path, dest_name: &str)
{
    let src = fixture_path(src_name);
    let dest = dest_dir.join(dest_name);

    fs::copy(&src, &dest).unwrap_or_else(|e|
    {
        panic!(
            "failed to copy fixture '{}' to '{}': {}",
            src.display(),
            dest.display(),
            e
        );
    });
}

#[test]
fn single_verified_intact_returns_zero()
{
    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .arg(fixture_path("verified_intact.jpg"))
        .assert()
        .code(0);
}

#[test]
fn single_unsigned_returns_zero()
{
    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .arg(fixture_path("unsigned.jpg"))
        .assert()
        .code(0);
}

#[test]
fn single_unverifiable_returns_one()
{
    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .arg(fixture_path("truncated.jpg"))
        .assert()
        .code(1);
}

#[test]
fn single_tampered_returns_two()
{
    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .arg(fixture_path("tampered.jpg"))
        .assert()
        .code(2);
}

#[test]
fn empty_directory_returns_thirty_two()
{
    let cwd = tempdir().expect("temp dir should be created");
    let empty_dir = cwd.path().join("empty");

    fs::create_dir_all(&empty_dir).expect("empty directory should be created");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&empty_dir)
        .assert()
        .code(32);
}

#[test]
fn batch_uniform_verified_intact_returns_zero_zero()
{
    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");

    fs::create_dir_all(&input_dir).expect("input directory should be created");
    copy_fixture("verified_intact.jpg", &input_dir, "a.jpg");
    copy_fixture("verified_intact.jpg", &input_dir, "b.jpg");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&input_dir)
        .assert()
        .code(0);
}

#[test]
fn batch_mixed_unsigned_and_verified_still_returns_zero_zero()
{
    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");

    fs::create_dir_all(&input_dir).expect("input directory should be created");
    copy_fixture("verified_intact.jpg", &input_dir, "verified.jpg");
    copy_fixture("unsigned.jpg", &input_dir, "unsigned.jpg");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&input_dir)
        .assert()
        .code(0);
}

#[test]
fn batch_with_unverifiable_and_verified_returns_eleven()
{
    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");

    fs::create_dir_all(&input_dir).expect("input directory should be created");
    copy_fixture("verified_intact.jpg", &input_dir, "verified.jpg");
    copy_fixture("truncated.jpg", &input_dir, "truncated.jpg");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&input_dir)
        .assert()
        .code(11);
}

#[test]
fn batch_with_tampered_and_verified_returns_twenty_one()
{
    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");

    fs::create_dir_all(&input_dir).expect("input directory should be created");
    copy_fixture("verified_intact.jpg", &input_dir, "verified.jpg");
    copy_fixture("tampered.jpg", &input_dir, "tampered.jpg");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&input_dir)
        .assert()
        .code(21);
}