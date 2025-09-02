use engine_core::{stub::StubApi, Engine};

#[tokio::test]
async fn scan_returns_stub_device() {
    let eng = Engine::new(StubApi);
    let devices = eng.scan().await.expect("scan ok");
    assert_eq!(devices.len(), 1);
    assert!(devices[0].instance_id.contains("VEN_8086"));
}

#[tokio::test]
async fn install_returns_stub_message() {
    let eng = Engine::new(StubApi);
    let msg = eng.install_from_inf("C:\\fake\\driver.inf").await.unwrap();
    assert!(msg.contains("pnputil /add-driver"));
}
