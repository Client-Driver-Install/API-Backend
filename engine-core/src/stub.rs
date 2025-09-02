use super::{DeviceInfo, SystemApi};
use async_trait::async_trait;

pub struct StubApi;

#[async_trait]
impl SystemApi for StubApi {
    async fn scan_devices(&self) -> anyhow::Result<Vec<DeviceInfo>> {
        Ok(vec![DeviceInfo {
            instance_id: "PCI\\VEN_8086&DEV_3E98".into(),
            description: "Stub Intel UHD Graphics".into(),
            driver_version: Some("27.20.100.9999".into()),
            status: "OK".into(),
            hardware_ids: vec!["PCI\\VEN_8086&DEV_3E98".into()],
        }])
    }

    async fn install_inf(&self, inf_path: &str) -> anyhow::Result<String> {
        Ok(format!(
            "(stub) would run: pnputil /add-driver {} /install",
            inf_path
        ))
    }
}
