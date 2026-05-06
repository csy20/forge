use assert_cmd::prelude::*;
use predicates::prelude::*;
use std::process::Command;

#[test]
fn test_dockerfile_valid() {
    let test_dir = tempfile::tempdir().unwrap();
    let original_dir = std::env::current_dir().unwrap();
    std::env::set_current_dir(test_dir.path()).unwrap();

    let mut cmd = Command::cargo_bin("forge").unwrap();
    cmd.arg("new")
        .arg("docker-test")
        .arg("--template")
        .arg("node-express");
    cmd.assert().success();

    let dockerfile_content = std::fs::read_to_string("docker-test/Dockerfile").unwrap();
    assert!(dockerfile_content.contains("FROM"));
    assert!(dockerfile_content.contains("WORKDIR"));
    assert!(dockerfile_content.contains("COPY"));
    assert!(dockerfile_content.contains("RUN"));
    assert!(dockerfile_content.contains("EXPOSE"));
    assert!(dockerfile_content.contains("CMD"));

    std::env::set_current_dir(&original_dir).unwrap();
}

#[test]
fn test_docker_compose_valid() {
    let test_dir = tempfile::tempdir().unwrap();
    let original_dir = std::env::current_dir().unwrap();
    std::env::set_current_dir(test_dir.path()).unwrap();

    let mut cmd = Command::cargo_bin("forge").unwrap();
    cmd.arg("new")
        .arg("compose-test")
        .arg("--template")
        .arg("node-express");
    cmd.assert().success();

    let compose_content = std::fs::read_to_string("compose-test/docker-compose.yml").unwrap();
    assert!(compose_content.contains("version"));
    assert!(compose_content.contains("services"));
    assert!(compose_content.contains("app"));
    assert!(compose_content.contains("build"));

    std::env::set_current_dir(&original_dir).unwrap();
}
