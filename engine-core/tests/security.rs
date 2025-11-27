use engine_core::security::validate_inf_path;
use std::fs::File;
use std::io::Write;
use tempfile::TempDir;

#[test]
fn test_validate_inf_path_valid() {
    let temp_dir = TempDir::new().unwrap();
    let inf_path = temp_dir.path().join("test.inf");

    let mut file = File::create(&inf_path).unwrap();
    writeln!(file, "[Version]\nSignature=\"$Windows NT$\"").unwrap();

    let result = validate_inf_path(inf_path.to_str().unwrap());
    assert!(result.is_ok());
}

#[test]
fn test_validate_inf_path_nonexistent() {
    let result = validate_inf_path("nonexistent.inf");
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("INF path not found"));
}

#[test]
fn test_validate_inf_path_wrong_extension() {
    let temp_dir = TempDir::new().unwrap();
    let txt_path = temp_dir.path().join("test.txt");

    let mut file = File::create(&txt_path).unwrap();
    writeln!(file, "not an inf file").unwrap();

    let result = validate_inf_path(txt_path.to_str().unwrap());
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Not an INF file"));
}

#[test]
fn test_validate_inf_path_case_insensitive() {
    let temp_dir = TempDir::new().unwrap();
    let inf_path = temp_dir.path().join("TEST.INF");

    let mut file = File::create(&inf_path).unwrap();
    writeln!(file, "[Version]\nSignature=\"$Windows NT$\"").unwrap();

    let result = validate_inf_path(inf_path.to_str().unwrap());
    assert!(result.is_ok());
}

#[test]
fn test_validate_inf_path_special_chars() {
    let temp_dir = TempDir::new().unwrap();
    let inf_path = temp_dir.path().join("driver-v1.2_test.inf");

    let mut file = File::create(&inf_path).unwrap();
    writeln!(file, "[Version]\nSignature=\"$Windows NT$\"").unwrap();

    let result = validate_inf_path(inf_path.to_str().unwrap());
    assert!(result.is_ok());
}

#[test]
fn test_validate_inf_path_directory_not_file() {
    let temp_dir = TempDir::new().unwrap();
    let dir_path = temp_dir.path().join("not_a_file.inf");
    std::fs::create_dir(&dir_path).unwrap();

    let result = validate_inf_path(dir_path.to_str().unwrap());
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("INF path not found"));
}

#[test]
fn test_validate_inf_path_empty_file() {
    let temp_dir = TempDir::new().unwrap();
    let inf_path = temp_dir.path().join("empty.inf");

    File::create(&inf_path).unwrap();

    let result = validate_inf_path(inf_path.to_str().unwrap());
    // Should be OK - we only validate existence and extension
    assert!(result.is_ok());
}

#[test]
fn test_validate_inf_path_multiple_extensions() {
    let temp_dir = TempDir::new().unwrap();
    let inf_path = temp_dir.path().join("driver.backup.inf");

    let mut file = File::create(&inf_path).unwrap();
    writeln!(file, "[Version]\nSignature=\"$Windows NT$\"").unwrap();

    let result = validate_inf_path(inf_path.to_str().unwrap());
    assert!(result.is_ok());
}
