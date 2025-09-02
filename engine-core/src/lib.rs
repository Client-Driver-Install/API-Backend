pub mod platform;
pub mod security;
pub mod stub;

use platform::{DeviceInfo, SystemApi};
use tracing::info;

pub struct Engine<T: SystemApi> {
    sys: T,
}

impl<T: SystemApi> Engine<T> {
    pub fn new(sys: T) -> Self {
        Self { sys }
    }

    pub async fn scan(&self) -> anyhow::Result<Vec<DeviceInfo>> {
        let list = self.sys.scan_devices().await?;
        info!(count = list.len(), "scan complete");
        Ok(list)
    }

    pub async fn install_from_inf(&self, inf: &str) -> anyhow::Result<String> {
        let out = self.sys.install_inf(inf).await?;
        Ok(out)
    }
}
