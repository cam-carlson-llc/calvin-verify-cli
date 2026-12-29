// verifier-cli/tests/everyday_use.rs

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::PathBuf;
use tempfile::tempdir;

fn fixture_path(rel: &str) -> PathBuf
{
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../.local/fixtures/c2pa/verification_states")
        .join(rel)
}

fn calverify(files: &[&str]) -> Command
{
    let mut command = Command::cargo_bin("calverify").expect("binary 'calverify' should build");
    command.args(files.iter().map(|name| fixture_path(name)));
    command
}

/// The file names in JSON Lines output, in order.
fn reported_names(command: &mut Command) -> Vec<String>
{
    let output = command.args(["--format", "jsonl"]).output().expect("calverify should run");

    String::from_utf8(output.stdout).unwrap().lines()
        .map(|line|
        {
            let record: serde_json::Value = serde_json::from_str(line).unwrap();
            let path = PathBuf::from(record["path"].as_str().unwrap());
            path.file_name().unwrap().to_string_lossy().into_owned()
        })
        .collect()
}

#[test]
fn several_files_are_checked_once_each_in_the_order_given()
{
    let names = reported_names(&mut calverify(&["unsigned.jpg", "tampered.jpg", "unsigned.jpg"]));

    assert_eq!(names, ["unsigned.jpg", "tampered.jpg"]);
}

#[test]
fn a_missing_file_does_not_stop_the_others()
{
    calverify(&["does-not-exist.jpg", "unsigned.jpg"])
        .assert()
        .code(66)
        .stdout(predicate::str::contains("UNSIGNED"))
        .stderr(predicate::str::contains("does-not-exist.jpg"));
}

#[test]
fn dash_reads_a_file_from_standard_input()
{
    calverify(&[])
        .arg("-")
        .write_stdin(fs::read(fixture_path("tampered.jpg")).unwrap())
        .assert()
        .code(2)
        .stdout(predicate::str::contains(r#""path": "-""#));

    calverify(&[]).args(["-", "--sort-to", "sorted"]).assert().code(64);
}

#[test]
fn only_filters_the_report_but_not_the_exit_code_or_summary()
{
    let files = ["tampered.jpg", "unsigned.jpg", "verified_intact.jpg"];

    let mut json = calverify(&files);
    json.args(["--only", "unsigned,verified_intact"]);
    assert_eq!(reported_names(&mut json), ["unsigned.jpg", "verified_intact.jpg"]);
    json.assert().code(2);

    calverify(&files)
        .args(["--format", "human", "--only", "unsigned"])
        .assert()
        .stdout(predicate::str::contains("tampered.jpg").not())
        .stdout(predicate::str::contains("3 files checked: 1 tampered, 1 unsigned, 1 verified intact"));
}

#[test]
fn quiet_prints_nothing_but_keeps_the_exit_code_and_report_file()
{
    let cwd = tempdir().unwrap();

    calverify(&["tampered.jpg"]).arg("--quiet").assert().code(2).stdout("").stderr("");

    calverify(&["tampered.jpg"]).current_dir(cwd.path()).args(["--quiet", "--out"]).assert().code(2).stdout("");
    assert!(fs::read_to_string(cwd.path().join("calverify-results.json")).unwrap().contains("TAMPERED"));
}

#[test]
fn piped_output_is_json_and_verbose_adds_detail_to_text()
{
    calverify(&["verified_intact.jpg"]).assert().stdout(predicate::str::starts_with("["));

    calverify(&["verified_intact.jpg"])
        .args(["--format", "human"])
        .assert()
        .stdout(predicate::str::contains("Certificate chain").not())
        .stdout(predicate::str::contains("\u{1b}").not());

    calverify(&["verified_intact.jpg"])
        .arg("--verbose")
        .assert()
        .stdout(predicate::str::contains("Certificate chain"));
}

#[test]
fn glob_accepts_braces_and_plain_file_names()
{
    let folder = |glob: &str|
    {
        let mut command = calverify(&["."]);
        command.args(["--glob", glob]);
        reported_names(&mut command)
    };

    assert_eq!(folder("tamp*.{jpg,png}"), ["tampered.jpg"]);
    assert_eq!(folder("**/uns*.{jpg,png}, tamp*.jpg"), ["tampered.jpg", "unsigned.jpg"]);
}

#[test]
fn completions_and_manual_print_without_an_input()
{
    for shell in ["bash", "zsh", "fish", "powershell"]
    {
        calverify(&[]).args(["--completions", shell]).assert().success().stdout(predicate::str::contains("calverify"));
    }

    calverify(&[]).arg("--man").assert().success().stdout(predicate::str::contains(".TH calverify"));
}

#[cfg(unix)]
#[test]
fn a_blocked_folder_is_named_and_the_empty_result_is_explained()
{
    use std::os::unix::fs::PermissionsExt;

    let cwd = tempdir().unwrap();
    let locked = cwd.path().join("locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();

    // Root ignores directory permissions, so there is nothing to observe there.
    if fs::read_dir(&locked).is_ok()
    {
        eprintln!("skipping: running with permission to read a mode 000 directory");
        return;
    }

    calverify(&[]).arg(cwd.path()).arg("--recursive")
        .assert()
        .code(66)
        .stderr(predicate::str::contains(format!("skipped {}", locked.display())))
        .stderr(predicate::str::contains("No matching files found."));
}

#[test]
fn every_supported_format_is_found_in_a_directory()
{
    let media = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../verifier-core/tests/media");
    let mut command = calverify(&[]);

    let names = reported_names(command.arg(media));

    assert_eq!(names, [
        "signed-fragmented.mp4", "signed.avif", "signed.heic", "signed.jpg", "signed.m4a", "signed.mov", "signed.mp4", "unsigned.jpg",
    ]);
    command.assert().code(0);
}

#[test]
fn exclude_skips_matching_files_and_whole_directories()
{
    let cwd = tempdir().unwrap();
    let place = |folder: &str, name: &str|
    {
        fs::create_dir_all(cwd.path().join(folder)).unwrap();
        fs::copy(fixture_path("unsigned.jpg"), cwd.path().join(folder).join(name)).unwrap();
    };
    place("Editor.app/icons", "icon.jpg");
    place("photos", "keep.jpg");
    place("photos", "draft-1.jpg");

    let names = |patterns: &str|
    {
        let mut command = calverify(&[]);
        command.arg(cwd.path()).args(["--recursive", "--exclude", patterns]);
        reported_names(&mut command)
    };

    assert_eq!(names("*.app"), ["draft-1.jpg", "keep.jpg"]);
    assert_eq!(names("*.app,draft-*"), ["keep.jpg"]);
    assert_eq!(names("photos/keep.jpg,Editor.app/icons"), ["draft-1.jpg"]);
}

#[test]
fn changed_heic_and_video_get_the_same_explanation_as_a_photo()
{
    let media = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../verifier-core/tests/media");

    for name in ["signed.jpg", "signed.heic", "signed.mp4"]
    {
        let mut changed = fs::read(media.join(name)).unwrap();
        changed.extend([0; 64]);

        calverify(&[])
            .args(["-", "--format", "human"])
            .write_stdin(changed)
            .assert()
            .code(2)
            .stdout(predicate::str::contains("File contents check: The file's contents don't match what the signed record expects."));
    }
}
