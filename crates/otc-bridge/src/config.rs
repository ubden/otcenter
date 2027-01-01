use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use otc_core::bridge::Pairing;
use serde::{Deserialize, Serialize};

use crate::{Result, tool::Tool};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub server: Pairing,
    /// Folders this computer agreed to share, with everything below them.
    pub allowed: Vec<PathBuf>,
    /// Programs this computer agreed to start.
    #[serde(default)]
    pub tools: Vec<Tool>,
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
        // One that was left over may be readable by others.
        let _ = fs::remove_file(&temp);
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&temp)?;
        file.write_all(&serde_json::to_vec_pretty(self)?)?;
        drop(file);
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

    /// Adds a program, or replaces the one with the same name.
    pub fn set_up(&mut self, tool: Tool) -> Result<()> {
        tool.check()?;
        self.tools.retain(|t| t.name != tool.name);
        self.tools.push(tool);
        Ok(())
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
            tools: vec![],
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
