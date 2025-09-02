use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

/// Valide un chemin INF côté UX (pas d'accès réseau, ni répertoires parents piégés)
pub fn validate_inf_path(p: &str) -> Result<PathBuf> {
    let path = Path::new(p);
    if !path.is_file() {
        bail!("INF path not found: {p}");
    }
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext != "inf" {
        bail!("Not an INF file: {p}");
    }
    Ok(path.canonicalize()?)
}
