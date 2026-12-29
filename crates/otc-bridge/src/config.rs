use std::{
    fs,
    path::{Path, PathBuf},
};

use otc_core::bridge::Pairing;
use serde::{Deserialize, Serialize};

use crate::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: Pairing,
    /// Folders this computer agreed to share, with everything below them.
    pub allowed: Vec<PathBuf>,
}

impl Config {
    /// In the profile of the user, because it contains the key of this bridge.
    pub fn default_path() -> Option<PathBuf> {
        let base = if cfg!(windows) {
            PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        } else {
            PathBuf::from(std::env::var_os("HOME")?).join(".config")
        };
        Some(base.join("OTCenter").join("bridge.json"))
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path)
            .map_err(|e| format!("this bridge is not paired yet ({}: {e})", path.display()))?;
        Ok(serde_json::from_str(&text)?)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temp = path.with_extension("new");
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&temp, fs::Permissions::from_mode(0o600))?;
        }
        fs::rename(&temp, path)?;
        Ok(())
    }

    pub fn allow(&mut self, folder: &Path) -> Result<PathBuf> {
        let real = fs::canonicalize(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        if !self.allowed.contains(&real) {
            self.allowed.push(real.clone());
        }
        Ok(real)
    }

    /// Resolves links and `..` first, so that no detour leads out of the allowed folders.
    pub fn permits(&self, path: &Path) -> std::io::Result<bool> {
        let real = fs::canonicalize(path)?;
        Ok(self.allowed.iter().any(|a| real.starts_with(a)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_allowed_folders_are_read() {
        let dir = tempfile::tempdir().unwrap();
        for d in ["projects/line", "projects-old", "private"] {
            fs::create_dir_all(dir.path().join(d)).unwrap();
        }
        let mut c = Config {
            server: Pairing {
                urls: vec![],
                fingerprint: String::new(),
                key: String::new(),
            },
            allowed: vec![],
        };
        c.allow(&dir.path().join("projects")).unwrap();
        let permits = |p: &str| c.permits(&dir.path().join(p)).unwrap();
        assert!(permits("projects"));
        assert!(permits("projects/line"));
        assert!(!permits("projects-old"));
        assert!(!permits("projects/../private"));
        assert!(c.permits(&dir.path().join("nothing")).is_err());
    }
}
