use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeviceInfo {
    pub instance_id: String,
    pub description: String,
    pub driver_version: Option<String>,
    pub status: String,
    pub hardware_ids: Vec<String>,
}

#[async_trait]
pub trait SystemApi: Send + Sync {
    async fn scan_devices(&self) -> anyhow::Result<Vec<DeviceInfo>>;
    async fn install_inf(&self, inf_path: &str) -> anyhow::Result<String>;
}
