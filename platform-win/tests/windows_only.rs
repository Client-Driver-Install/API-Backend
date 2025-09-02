#[cfg(windows)]
#[tokio::test]
async fn pnputil_exists() {
    use std::process::Command;
    let status = Command::new("pnputil").arg("/?").status().unwrap();
    assert!(status.success());
}
