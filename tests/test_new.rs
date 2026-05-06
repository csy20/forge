use assert_cmd::prelude::*;
use predicates::prelude::*;
use std::process::Command;

#[test]
fn test_list_templates() {
    let mut cmd = Command::cargo_bin("forge").unwrap();
    cmd.arg("list");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("node-express"))
        .stdout(predicate::str::contains("react-vite"))
        .stdout(predicate::str::contains("rust-lib"))
        .stdout(predicate::str::contains("fullstack"));
}

#[test]
fn test_new_creates_project() {
    let test_dir = tempfile::tempdir().unwrap();
    let test_path = test_dir.path().to_path_buf();
    let original_dir = std::env::current_dir().unwrap();
    std::env::set_current_dir(&test_path).unwrap();

    let mut cmd = Command::cargo_bin("forge").unwrap();
    cmd.arg("new")
        .arg("my-project")
        .arg("--template")
        .arg("node-express");
    cmd.assert().success();

    assert!(test_path.join("my-project").exists());
    assert!(test_path.join("my-project/package.json").exists());
    assert!(test_path.join("my-project/Dockerfile").exists());
    assert!(test_path.join("my-project/forge.toml").exists());
    assert!(test_path.join("my-project/README.md").exists());

    std::env::set_current_dir(&original_dir).unwrap();
}

#[test]
fn test_new_duplicate_fails() {
    let test_dir = tempfile::Builder::new()
        .prefix("forge-test-")
        .tempdir()
        .unwrap();
    let test_path = test_dir.path().to_path_buf();
    let original_dir = std::env::current_dir().unwrap();
    std::env::set_current_dir(&test_path).unwrap();

    {
        let mut cmd = Command::cargo_bin("forge").unwrap();
        cmd.arg("new")
            .arg("duplicate-test")
            .arg("--template")
            .arg("node-express");
        cmd.assert().success();
    }

    {
        let mut cmd2 = Command::cargo_bin("forge").unwrap();
        cmd2.arg("new")
            .arg("duplicate-test")
            .arg("--template")
            .arg("node-express");
        cmd2.assert()
            .failure()
            .stderr(predicate::str::contains("already exists"));
    }

    std::env::set_current_dir(&original_dir).unwrap();
}

#[test]
fn test_new_invalid_template() {
    let test_dir = tempfile::tempdir().unwrap();
    let original_dir = std::env::current_dir().unwrap();
    std::env::set_current_dir(test_dir.path()).unwrap();

    let mut cmd = Command::cargo_bin("forge").unwrap();
    cmd.arg("new")
        .arg("test-proj")
        .arg("--template")
        .arg("invalid-template");
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("not found"));

    std::env::set_current_dir(&original_dir).unwrap();
}

#[test]
fn test_version() {
    let mut cmd = Command::cargo_bin("forge").unwrap();
    cmd.arg("--version");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("0.1.0"));
}

#[test]
fn test_help() {
    let mut cmd = Command::cargo_bin("forge").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("forge"));
}
