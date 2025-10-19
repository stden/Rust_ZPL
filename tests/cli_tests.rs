use assert_fs::prelude::*;
use predicates::prelude::*;
use std::process::Command;

fn get_executable_path() -> &'static str {
    env!("CARGO_BIN_EXE_rust_zpl")
}

#[test]
fn test_cli_help() {
    let output = Command::new(get_executable_path())
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage: rust_zpl [OPTIONS] <INPUT> <OUTPUT>"));
}

#[test]
fn test_cli_simple_conversion() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("input.zpl");
    input_file
        .write_str("^XA^FO50,50^FDHello World^FS^XZ")
        .unwrap();
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg(input_file.path())
        .arg(output_file.path())
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output_file.assert(predicate::path::exists());
    output_file.assert(predicate::path::is_file());
}

#[test]
fn test_cli_non_existent_input_file() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("non_existent.zpl");
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg(input_file.path())
        .arg(output_file.path())
        .output()
        .expect("Failed to execute command");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("No such file or directory"));
}

#[test]
fn test_cli_invalid_zpl() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("invalid.zpl");
    input_file.write_str("^XA^FDInvalid^XZ").unwrap(); // Missing ^FS
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg(input_file.path())
        .arg(output_file.path())
        .output()
        .expect("Failed to execute command");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("unexpected command outside label"),
        "stderr: {}",
        stderr
    );
}
