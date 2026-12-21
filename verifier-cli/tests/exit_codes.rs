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

fn calverify() -> Command
{
    Command::cargo_bin("calverify").expect("binary 'calverify' should build")
}

/// Verifies a temporary folder holding the named fixtures and returns its exit code assertion.
fn verify_folder_of(fixtures: &[&str]) -> assert_cmd::assert::Assert
{
    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");
    fs::create_dir_all(&input_dir).expect("input directory should be created");

    for (i, name) in fixtures.iter().enumerate()
    {
        copy_fixture(name, &input_dir, &format!("{}-{}", i, name));
    }

    calverify().current_dir(cwd.path()).arg(&input_dir).assert()
}

#[test]
fn single_clean_results_return_zero()
{
    for name in ["verified_intact.jpg", "unsigned.jpg"]
    {
        calverify().arg(fixture_path(name)).assert().code(0);
    }
}

#[test]
fn single_unverifiable_returns_one()
{
    calverify().arg(fixture_path("truncated.jpg")).assert().code(1);
}

#[test]
fn single_tampered_returns_two()
{
    calverify().arg(fixture_path("tampered.jpg")).assert().code(2);
}

#[test]
fn batch_of_clean_results_returns_zero()
{
    verify_folder_of(&["verified_intact.jpg", "verified_intact.jpg"]).code(0);
    verify_folder_of(&["verified_intact.jpg", "unsigned.jpg"]).code(0);
}

#[test]
fn batch_returns_the_same_code_as_its_worst_single_file()
{
    verify_folder_of(&["verified_intact.jpg", "truncated.jpg"]).code(1);
    verify_folder_of(&["truncated.jpg", "truncated.jpg"]).code(1);
    verify_folder_of(&["verified_intact.jpg", "tampered.jpg"]).code(2);
    verify_folder_of(&["tampered.jpg", "truncated.jpg", "unsigned.jpg"]).code(2);
}

#[test]
fn invalid_arguments_return_sixty_four()
{
    let cwd = tempdir().expect("temp dir should be created");

    calverify().arg(cwd.path()).args(["--glob", "["]).assert().code(64);
    calverify().arg(cwd.path()).arg("--not-an-option").assert().code(64);
    calverify().assert().code(64);
}

#[test]
fn missing_input_returns_sixty_six()
{
    let cwd = tempdir().expect("temp dir should be created");

    calverify().arg(cwd.path().join("does-not-exist.jpg")).assert().code(66);
}

#[test]
fn empty_directory_returns_sixty_six()
{
    let cwd = tempdir().expect("temp dir should be created");

    calverify().arg(cwd.path()).assert().code(66);
}

#[cfg(unix)]
#[test]
fn unreadable_file_in_batch_returns_sixty_six()
{
    use std::os::unix::fs::PermissionsExt;

    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");
    fs::create_dir_all(&input_dir).expect("input directory should be created");
    copy_fixture("unsigned.jpg", &input_dir, "readable.jpg");
    copy_fixture("unsigned.jpg", &input_dir, "locked.jpg");

    let locked = input_dir.join("locked.jpg");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000))
        .expect("permissions should be settable");

    // Root ignores file permissions, so there is nothing to observe there.
    if fs::read(&locked).is_ok()
    {
        eprintln!("skipping: running with permission to read a mode 000 file");
        return;
    }

    calverify().arg(&input_dir).assert().code(66);
    calverify().arg(&locked).assert().code(66);
}

#[test]
fn sort_to_path_that_is_a_file_returns_seventy_three()
{
    let cwd = tempdir().expect("temp dir should be created");
    let not_a_dir = cwd.path().join("taken");
    fs::write(&not_a_dir, b"").expect("placeholder file should be written");

    calverify()
        .arg(fixture_path("verified_intact.jpg"))
        .arg("--sort-to")
        .arg(&not_a_dir)
        .assert()
        .code(73);
}

#[test]
fn help_and_version_succeed()
{
    for flag in ["--help", "--version"]
    {
        calverify().arg(flag).assert().success();
    }
}
