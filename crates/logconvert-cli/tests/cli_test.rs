//! Tests for CLI tool

use assert_cmd::Command;
use predicates::prelude::*;
use std::path::Path;

#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("LogConvert - Video log conversion tool"));
}

#[test]
fn test_cli_version() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.arg("--version");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("logconvert"));
}

#[test]
fn test_cli_probe_help() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["probe", "--help"]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Probe video file metadata"));
}

#[test]
fn test_cli_convert_help() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["convert", "--help"]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Convert a video file"));
}

#[test]
fn test_cli_batch_help() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["batch", "--help"]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Batch convert multiple files"));
}

#[test]
fn test_cli_lut_bake_help() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["lut-bake", "--help"]);
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Bake LUTs with grade parameters"));
}

#[test]
fn test_cli_probe_json() {
    // Test with a non-existent file to check error handling
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["probe", "nonexistent.mov", "--json"]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Failed to probe"));
}

#[test]
fn test_cli_convert_missing_args() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["convert", "input.mov"]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn test_cli_convert_missing_output() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["convert", "input.mov", "--to-log", "logc3"]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn test_cli_batch_missing_args() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["batch", "input1.mov", "input2.mov"]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn test_cli_lut_bake_missing_args() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["lut-bake", "grade.json"]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn test_cli_verbose_flag() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["--verbose", "probe", "nonexistent.mov"]);
    cmd.assert()
        .failure(); // Expected to fail because file doesn't exist
}

#[test]
fn test_cli_log_format_parsing() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["convert", "input.mov", "--to-log", "invalid_format", "-o", "output.mov"]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("invalid"));
}

#[test]
fn test_cli_codec_parsing() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args(["convert", "input.mov", "--to-log", "logc3", "--codec", "invalid_codec", "-o", "output.mov"]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("invalid"));
}