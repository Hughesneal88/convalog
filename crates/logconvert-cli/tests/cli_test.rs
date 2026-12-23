//! Tests for CLI tool

use assert_cmd::Command;
use logconvert_core::grade::GradeParams;
use predicates::prelude::*;
use tempfile::NamedTempFile;

#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.arg("--help");
    cmd.assert().success().stdout(predicate::str::contains(
        "LogConvert - Video log conversion tool",
    ));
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
    cmd.assert().failure(); // Expected to fail because file doesn't exist
}

#[test]
fn test_cli_log_format_parsing() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args([
        "convert",
        "input.mov",
        "--to-log",
        "invalid_format",
        "-o",
        "output.mov",
    ]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("invalid"));
}

#[test]
fn test_cli_codec_parsing() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args([
        "convert",
        "input.mov",
        "--to-log",
        "logc3",
        "--codec",
        "invalid_codec",
        "-o",
        "output.mov",
    ]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("invalid"));
}

#[test]
fn test_cli_bit_depth_validation() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args([
        "convert",
        "input.mov",
        "--to-log",
        "logc3",
        "--bit-depth",
        "5",
        "-o",
        "output.mov",
    ]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("invalid"));
}

#[test]
fn test_cli_log_format_case_insensitive() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args([
        "convert",
        "input.mov",
        "--to-log",
        "LOGc3",
        "-o",
        "output.mov",
    ]);
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("invalid"));
}

#[test]
fn test_cli_convert_multiple_luts() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args([
        "convert",
        "input.mov",
        "--to-log",
        "logc3",
        "--lut",
        "lut1.cube",
        "--lut",
        "lut2.cube",
        "-o",
        "output.mov",
    ]);
    // Should not fail due to argument parsing (will fail on file not found)
    cmd.assert().failure().stderr(
        predicate::str::contains("not found")
            .or(predicate::str::contains("No such file"))
            .or(predicate::str::contains("cannot find the file")),
    );
}

#[test]
fn test_cli_convert_overwrite_flag() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args([
        "convert",
        "input.mov",
        "--to-log",
        "logc3",
        "-o",
        "output.mov",
        "--overwrite",
    ]);
    // Should not fail due to argument parsing (will fail on file not found)
    cmd.assert().failure().stderr(
        predicate::str::contains("not found")
            .or(predicate::str::contains("No such file"))
            .or(predicate::str::contains("cannot find the file")),
    );
}

#[test]
fn test_cli_convert_from_log_flag() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args([
        "convert",
        "input.mov",
        "--to-log",
        "logc3",
        "--from-log",
        "slog3",
        "-o",
        "output.mov",
    ]);
    // Should not fail due to argument parsing (will fail on file not found)
    cmd.assert().failure().stderr(
        predicate::str::contains("not found")
            .or(predicate::str::contains("No such file"))
            .or(predicate::str::contains("cannot find the file")),
    );
}

#[test]
fn test_cli_batch_codec_container_bitdepth() {
    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args([
        "batch",
        "input1.mov",
        "input2.mov",
        "--to-log",
        "logc3",
        "--preset",
        "hq",
        "--codec",
        "prores422hq",
        "--container",
        "mov",
        "--bit-depth",
        "12",
    ]);
    // Should not fail due to argument parsing
    cmd.assert().success();
}

#[test]
fn test_grade_json_validation() {
    // Create a temporary invalid grade JSON file
    let temp_file = NamedTempFile::new().unwrap();
    let mut params = GradeParams::default();
    params.primary.lift = [2.0, 0.0, 0.0]; // Invalid lift value > 1.0
    std::fs::write(temp_file.path(), serde_json::to_string(&params).unwrap()).unwrap();

    let mut cmd = Command::cargo_bin("logconvert").unwrap();
    cmd.args([
        "convert",
        "input.mov",
        "--to-log",
        "logc3",
        "--grade",
        temp_file.path().to_str().unwrap(),
        "-o",
        "output.mov",
    ]);
    cmd.assert().failure().stderr(predicate::str::contains(
        "Primary lift values must be between -1.0 and 1.0",
    ));
}
