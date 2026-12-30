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
        .write_str("^XA^FO1,1^GB5,5,2^FS^XZ\n^XA^FO10,10^GB5,5,2^FS^XZ\n^XA^FO20,20^GB5,5,2^FS^XZ")
        .unwrap();
    let output_file = temp.child("output.png");

    let output = Command::new(get_executable_path())
        .args(["--label", "1", "-w", "32", "-H", "32"])
        .arg(input_file.path())
        .arg(output_file.path())
        .output()
        .expect("Failed to execute command");

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let pixels = image::open(output_file.path()).unwrap().to_luma8();
    assert_eq!(pixels.get_pixel(1, 1)[0], 255);
    assert_eq!(pixels.get_pixel(10, 10)[0], 0);
    assert_eq!(pixels.get_pixel(20, 20)[0], 255);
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

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("input did not produce any printable labels"),
        "{stderr}"
    );
    assert!(!output_file.path().exists());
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

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("label index 99 is out of bounds (parsed 1 labels)"),
        "{stderr}"
    );
    assert!(!output_file.path().exists());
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

#[test]
fn test_cli_falls_back_to_first_printable_label() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input = temp.child("labels.zpl");
    input
        .write_str("^XA^PW32^XZ^XA^FO4,4^GB10,10,3^FS^XZ^XA^XZ")
        .unwrap();

    for (index, message) in [
        ("0", "falling back to first printable label 1"),
        ("2", "using label 1 instead"),
    ] {
        let png = temp.child(format!("{index}.png"));
        let output = Command::new(get_executable_path())
            .args(["--label", index, "-w", "32", "-H", "32"])
            .arg(input.path())
            .arg(png.path())
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stderr}");
        assert!(stderr.contains(message), "{stderr}");
        assert!(stderr.contains("rendering label 1 of 3"), "{stderr}");
        let pixels = image::open(png.path()).unwrap().to_luma8();
        assert_eq!(pixels.dimensions(), (32, 32));
        assert_eq!(pixels.get_pixel(4, 4)[0], 0);
        assert_eq!(pixels.get_pixel(0, 0)[0], 255);
    }
}

#[test]
fn test_cli_warns_and_renders_blank_when_every_label_is_empty() {
    let temp = assert_fs::TempDir::new().unwrap();
    let input = temp.child("setup.zpl");
    input.write_str("^XA^PW32^XZ").unwrap();
    let png = temp.child("blank.png");
    let output = Command::new(get_executable_path())
        .args(["-w", "32", "-H", "32"])
        .arg(input.path())
        .arg(png.path())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(
        stderr.contains("selected label 0 has no renderable elements"),
        "{stderr}"
    );
    let pixels = image::open(png.path()).unwrap().to_luma8();
    assert_eq!(pixels.dimensions(), (32, 32));
    assert!(pixels.iter().all(|&p| p == 255));
}
