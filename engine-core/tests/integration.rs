use engine_core::{security::validate_inf_path, stub::StubApi, Engine};
use std::fs::File;
use std::io::Write;
use tempfile::TempDir;

#[tokio::test]
async fn test_complete_workflow_scan() {
    // Test du cycle complet: création engine -> scan
    let eng = Engine::new(StubApi);
    let devices = eng.scan().await;

    assert!(devices.is_ok());
    let devices = devices.unwrap();
    assert!(!devices.is_empty());
}

#[tokio::test]
async fn test_complete_workflow_install() {
    // Test du cycle complet: validation -> installation
    let temp_dir = TempDir::new().unwrap();
    let inf_path = temp_dir.path().join("test.inf");

    let mut file = File::create(&inf_path).unwrap();
    writeln!(file, "[Version]\nSignature=\"$Windows NT$\"").unwrap();

    // Valider le chemin
    let validated = validate_inf_path(inf_path.to_str().unwrap());
    assert!(validated.is_ok());

    // Installer
    let eng = Engine::new(StubApi);
    let result = eng
        .install_from_inf(validated.unwrap().to_str().unwrap())
        .await;

    assert!(result.is_ok());
    assert!(result.unwrap().contains("pnputil"));
}

#[tokio::test]
async fn test_error_handling_invalid_path() {
    // Test de gestion d'erreur: chemin invalide
    let result = validate_inf_path("/nonexistent/path/driver.inf");
    assert!(result.is_err());
}

#[tokio::test]
async fn test_error_handling_wrong_extension() {
    // Test de gestion d'erreur: mauvaise extension
    let temp_dir = TempDir::new().unwrap();
    let txt_path = temp_dir.path().join("not_inf.txt");

    File::create(&txt_path).unwrap();

    let result = validate_inf_path(txt_path.to_str().unwrap());
    assert!(result.is_err());
}

#[tokio::test]
async fn test_concurrent_scans() {
    // Test de scans concurrents
    let eng = Engine::new(StubApi);

    let scan1 = eng.scan();
    let scan2 = eng.scan();

    let (result1, result2) = tokio::join!(scan1, scan2);

    assert!(result1.is_ok());
    assert!(result2.is_ok());
}

#[tokio::test]
async fn test_scan_with_tracing() {
    // Test avec logging activé
    let _subscriber = tracing_subscriber::fmt().with_test_writer().try_init();

    let eng = Engine::new(StubApi);
    let devices = eng.scan().await;

    assert!(devices.is_ok());
}
