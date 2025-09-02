use anyhow::Result;
use tracing_subscriber::{fmt, EnvFilter};

use engine_core::{security::validate_inf_path, Engine};

#[cfg(not(windows))]
use engine_core::stub::StubApi;
#[cfg(windows)]
use platform_win::WinApi;

#[tokio::main]
async fn main() -> Result<()> {
    // Logs lisibles & contrôlables via RUST_LOG=info ./driver-cli ...
    fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .init();

    #[cfg(windows)]
    let sys = WinApi;

    #[cfg(not(windows))]
    let sys = StubApi;

    let eng = Engine::new(sys);

    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("scan") => {
            let devices = eng.scan().await?;
            println!("{}", serde_json::to_string_pretty(&devices)?);
        }
        Some("install") => {
            let inf = args
                .next()
                .expect("usage: driver-cli install <path-to-inf>");
            let inf = validate_inf_path(&inf)?.to_string_lossy().to_string();
            let out = eng.install_from_inf(&inf).await?;
            println!("{out}");
        }
        _ => {
            eprintln!(
                "Usage:
  driver-cli scan
  driver-cli install <path-to-inf>"
            );
        }
    }

    Ok(())
}
