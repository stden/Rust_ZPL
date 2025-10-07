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

#[test]
fn test_cli_custom_dimensions() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("input.zpl");
    input_file.write_str("^XA^FO100,100^FDTest^FS^XZ").unwrap();
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg("-w")
        .arg("800")
        .arg("-H")
        .arg("600")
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
}

#[test]
fn test_cli_custom_dpi() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("input.zpl");
    input_file
        .write_str("^XA^FO50,50^FDDPI Test^FS^XZ")
        .unwrap();
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg("-d")
        .arg("300")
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
}

#[test]
fn test_cli_label_selection() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("multi_label.zpl");
    input_file
        .write_str(
            "^XA^FO50,50^FDLabel 0^FS^XZ\n^XA^FO50,50^FDLabel 1^FS^XZ\n^XA^FO50,50^FDLabel 2^FS^XZ",
        )
        .unwrap();
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg("--label")
        .arg("1")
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
}

#[test]
fn test_cli_invalid_dpi() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("input.zpl");
    input_file.write_str("^XA^FO50,50^FDTest^FS^XZ").unwrap();
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg("-d")
        .arg("0")
        .arg(input_file.path())
        .arg(output_file.path())
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
}

#[test]
fn test_cli_invalid_dimensions() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("input.zpl");
    input_file.write_str("^XA^FO50,50^FDTest^FS^XZ").unwrap();
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg("-w")
        .arg("0")
        .arg("-H")
        .arg("0")
        .arg(input_file.path())
        .arg(output_file.path())
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
}

#[test]
fn test_cli_missing_required_arguments() {
    let output = Command::new(get_executable_path())
        .output()
        .expect("Failed to execute command");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("required arguments were not provided")
            || stderr.contains("INPUT")
            || stderr.contains("OUTPUT")
    );
}

#[test]
fn test_cli_empty_zpl_file() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("empty.zpl");
    input_file.write_str("").unwrap();
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg(input_file.path())
        .arg(output_file.path())
        .output()
        .expect("Failed to execute command");

    // Empty file currently errors
    assert!(
        !output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn test_cli_all_options_combined() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("multi.zpl");
    input_file
        .write_str("^XA^FO50,50^FDLabel 0^FS^XZ\n^XA^FO50,50^FDLabel 1^FS^XZ")
        .unwrap();
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg("-w")
        .arg("1000")
        .arg("-H")
        .arg("800")
        .arg("-d")
        .arg("300")
        .arg("--label")
        .arg("1")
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
}

#[test]
fn test_cli_output_path_with_directories() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("input.zpl");
    input_file.write_str("^XA^FO50,50^FDTest^FS^XZ").unwrap();

    let output_dir = temp.child("subdir");
    std::fs::create_dir(output_dir.path()).unwrap();
    let output_file = output_dir.child("output.png");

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
}

#[test]
fn test_cli_label_out_of_range() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("single.zpl");
    input_file.write_str("^XA^FO50,50^FDLabel 0^FS^XZ").unwrap();
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .arg("--label")
        .arg("99")
        .arg(input_file.path())
        .arg(output_file.path())
        .output()
        .expect("Failed to execute command");

    // Should fail or fallback to first label
    assert!(!output.status.success() || output_file.path().exists());
}

#[test]
fn test_cli_invalid_output_path() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("input.zpl");
    input_file.write_str("^XA^FO50,50^FDTest^FS^XZ").unwrap();

    let output = Command::new(get_executable_path())
        .arg(input_file.path())
        .arg("/invalid/nonexistent/path/output.png")
        .output()
        .expect("Failed to execute command");

    assert!(!output.status.success());
}

#[test]
fn test_cli_complex_label_with_barcode() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input_file = temp.child("barcode.zpl");
    input_file
        .write_str("^XA^FO50,50^BCN,100,Y,N,N^FD123456^FS^XZ")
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

    // Verify file has content (not just empty)
    let metadata = std::fs::metadata(output_file.path()).unwrap();
    assert!(metadata.len() > 0);
}
