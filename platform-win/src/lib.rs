use async_trait::async_trait;
use engine_core::platform::{DeviceInfo, SystemApi};

pub struct WinApi;

#[async_trait]
impl SystemApi for WinApi {
    async fn scan_devices(&self) -> anyhow::Result<Vec<DeviceInfo>> {
        #[cfg(windows)]
        {
            // TODO: énumérer via SetupAPI (SetupDiGetClassDevsW, SetupDiEnumDeviceInfo, etc.)
            // Retour minimal pour première inté
            Ok(Vec::new())
        }
        #[cfg(not(windows))]
        {
            anyhow::bail!("WinApi only available on Windows");
        }
    }

    async fn install_inf(&self, _inf_path: &str) -> anyhow::Result<String> {
        #[cfg(windows)]
        {
            use std::process::Command;
            let out = Command::new("pnputil")
                .args(["/add-driver", _inf_path, "/install"])
                .output()?;
            if out.status.success() {
                Ok(String::from_utf8_lossy(&out.stdout).to_string())
            } else {
                anyhow::bail!(String::from_utf8_lossy(&out.stderr).to_string())
            }
        }
        #[cfg(not(windows))]
        {
            anyhow::bail!("WinApi only available on Windows");
        }
    }
}
