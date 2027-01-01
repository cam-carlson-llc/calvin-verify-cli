// verifier-cli/tests/sorting.rs

use assert_cmd::Command;
use std::fs;
use std::io::BufRead;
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

fn copy_fixture(src_name: &str, dest_dir: &Path, dest_name: &str) -> PathBuf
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

    dest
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

#[test]
fn sort_to_creates_status_directories_and_copies_files()
{
    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");
    let sort_dir = cwd.path().join("classified");

    fs::create_dir_all(&input_dir).expect("input directory should be created");

    copy_fixture("verified_intact.jpg", &input_dir, "verified_intact.jpg");
    copy_fixture("tampered.jpg", &input_dir, "tampered.jpg");
    copy_fixture("unsigned.jpg", &input_dir, "unsigned.jpg");
    copy_fixture("truncated.jpg", &input_dir, "truncated.jpg");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&input_dir)
        .arg("--format")
        .arg("jsonl")
        .arg("--sort-to")
        .arg(&sort_dir)
        .assert()
        .code(2);

    assert_file_exists(&sort_dir.join("verified_intact").join("verified_intact.jpg"));
    assert_file_exists(&sort_dir.join("tampered").join("tampered.jpg"));
    assert_file_exists(&sort_dir.join("unsigned").join("unsigned.jpg"));
    assert_file_exists(&sort_dir.join("unverifiable").join("truncated.jpg"));
}

#[test]
fn sort_to_auto_increments_on_name_collision()
{
    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");
    let sort_dir = cwd.path().join("classified");

    fs::create_dir_all(&input_dir).expect("input directory should be created");

    copy_fixture("verified_intact.jpg", &input_dir, "same.jpg");
    copy_fixture("verified_intact.jpg", &input_dir, "same.png.jpg");

    // Rename second file to same basename in a nested directory so both end up colliding
    let nested = input_dir.join("nested");
    fs::create_dir_all(&nested).expect("nested directory should be created");
    let second = copy_fixture("verified_intact.jpg", &nested, "same.jpg");

    assert!(second.exists());

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&input_dir)
        .arg("--recursive")
        .arg("--format")
        .arg("jsonl")
        .arg("--sort-to")
        .arg(&sort_dir)
        .assert()
        .success();

    assert_file_exists(&sort_dir.join("verified_intact").join("same.jpg"));
    assert_file_exists(&sort_dir.join("verified_intact").join("same-1.jpg"));
}

#[test]
fn sort_to_and_out_same_path_treats_out_as_file_when_no_trailing_slash()
{
    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");
    let bundle_dir = cwd.path().join("bundle");

    fs::create_dir_all(&input_dir).expect("input directory should be created");

    copy_fixture("verified_intact.jpg", &input_dir, "verified_intact.jpg");
    copy_fixture("tampered.jpg", &input_dir, "tampered.jpg");

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&input_dir)
        .arg("--format")
        .arg("jsonl")
        .arg("--sort-to")
        .arg(&bundle_dir)
        .arg("--out")
        .arg(&bundle_dir)
        .assert()
        .code(2);

    assert_file_exists(&cwd.path().join("bundle.jsonl"));
    assert_file_exists(&bundle_dir.join("verified_intact").join("verified_intact.jpg"));
    assert_file_exists(&bundle_dir.join("tampered").join("tampered.jpg"));
}

#[test]
fn out_trailing_slash_treats_path_as_directory_and_creates_default_report_inside()
{
    let cwd = tempdir().expect("temp dir should be created");
    let fixture = fixture_path("verified_intact.jpg");
    let out_dir = cwd.path().join("reports");

    let out_arg = format!("{}/", out_dir.display());

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&fixture)
        .arg("--format")
        .arg("jsonl")
        .arg("--out")
        .arg(&out_arg)
        .assert()
        .success();

    assert_file_exists(&out_dir.join("calverify-results.jsonl"));
}

#[test]
fn sort_to_creates_base_directory_when_missing()
{
    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");
    let sort_dir = cwd.path().join("new-classified");

    fs::create_dir_all(&input_dir).expect("input directory should be created");
    copy_fixture("unsigned.jpg", &input_dir, "unsigned.jpg");

    assert!(!sort_dir.exists());

    Command::cargo_bin("calverify")
        .expect("binary 'calverify' should build")
        .current_dir(cwd.path())
        .arg(&input_dir)
        .arg("--format")
        .arg("json")
        .arg("--sort-to")
        .arg(&sort_dir)
        .assert()
        .success();

    assert!(sort_dir.exists());
    assert_file_exists(&sort_dir.join("unsigned").join("unsigned.jpg"));
}

#[test]
fn sort_to_inside_the_scanned_directory_does_not_scan_its_own_copies()
{
    let cwd = tempdir().expect("temp dir should be created");
    let input_dir = cwd.path().join("input");

    fs::create_dir_all(&input_dir).expect("input directory should be created");
    copy_fixture("unsigned.jpg", &input_dir, "unsigned.jpg");

    for _ in 0..2
    {
        let output = Command::cargo_bin("calverify")
            .expect("binary 'calverify' should build")
            .arg(&input_dir)
            .args(["--recursive", "--format", "jsonl", "--sort-to"])
            .arg(input_dir.join("sorted"))
            .assert()
            .success();

        assert_eq!(output.get_output().stdout.lines().count(), 1);
    }
}

#[test]
fn sort_to_warns_about_files_that_were_already_in_a_status_folder()
{
    let cwd = tempdir().unwrap();
    let delivery = cwd.path().join("delivery");
    let planted = delivery.join("verified_intact");
    fs::create_dir_all(&planted).unwrap();
    copy_fixture("tampered.jpg", &planted, "evidence.jpg");
    copy_fixture("unsigned.jpg", &delivery, "photo.jpg");

    Command::cargo_bin("calverify").unwrap()
        .arg(&delivery)
        .args(["--recursive", "--sort-to"])
        .arg(&delivery)
        .assert()
        .code(0)
        .stderr(predicates::str::contains(format!("Warning: {} already has files", planted.display())))
        .stderr(predicates::str::contains("Warning:").count(1));
}

#[cfg(unix)]
#[test]
fn sort_to_never_writes_through_a_link()
{
    use std::os::unix::fs::symlink;

    let cwd = tempdir().unwrap();
    let elsewhere = cwd.path().join("elsewhere");
    let sorted = cwd.path().join("sorted");
    let unsigned = sorted.join("unsigned");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::create_dir_all(&unsigned).unwrap();
    let photo = copy_fixture("unsigned.jpg", cwd.path(), "photo.jpg");

    let sort = || Command::cargo_bin("calverify").unwrap().arg(&photo).arg("--sort-to").arg(&sorted).assert();

    symlink(elsewhere.join("written.jpg"), unsigned.join("photo.jpg")).unwrap();
    sort().code(0);
    assert_file_exists(&unsigned.join("photo-1.jpg"));

    fs::remove_dir_all(&unsigned).unwrap();
    symlink(&elsewhere, &unsigned).unwrap();
    sort().code(73).stderr(predicates::str::contains("is a link"));

    assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
}
