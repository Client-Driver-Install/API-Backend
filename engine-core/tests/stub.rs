use engine_core::{stub::StubApi, Engine};

#[tokio::test]
async fn stub_scan_returns_device() {
    let eng = Engine::new(StubApi);
    let devices = eng.scan().await.expect("scan should succeed");

    assert_eq!(devices.len(), 1);
    assert_eq!(devices[0].instance_id, "PCI\\VEN_8086&DEV_3E98");
    assert_eq!(devices[0].description, "Stub Intel UHD Graphics");
    assert_eq!(devices[0].driver_version, Some("27.20.100.9999".into()));
    assert_eq!(devices[0].status, "OK");
}

#[tokio::test]
async fn stub_install_returns_message() {
    let eng = Engine::new(StubApi);
    let msg = eng.install_from_inf("C:\\driver.inf").await.unwrap();

    assert!(msg.contains("pnputil"));
    assert!(msg.contains("/add-driver"));
    assert!(msg.contains("C:\\driver.inf"));
}

#[tokio::test]
async fn stub_install_with_unix_path() {
    let eng = Engine::new(StubApi);
    let msg = eng.install_from_inf("/tmp/driver.inf").await.unwrap();

    assert!(msg.contains("/tmp/driver.inf"));
}

#[tokio::test]
async fn stub_multiple_scans() {
    let eng = Engine::new(StubApi);

    let devices1 = eng.scan().await.unwrap();
    let devices2 = eng.scan().await.unwrap();

    // StubApi should return consistent results
    assert_eq!(devices1.len(), devices2.len());
    assert_eq!(devices1[0].instance_id, devices2[0].instance_id);
}
