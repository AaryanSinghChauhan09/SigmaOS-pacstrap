// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-pacstrap: Install packages to new system
//!
//! Package installation for Arch Linux during system installation.

#![forbid(unsafe_code)]

use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Package {
    pub name: String,
    pub version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PacstrapError {
    EmptyTarget,
    EmptyPackage,
}

impl fmt::Display for PacstrapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTarget => write!(f, "target directory must not be empty"),
            Self::EmptyPackage => write!(f, "package name must not be empty"),
        }
    }
}

impl std::error::Error for PacstrapError {}

pub struct Pacstrap {
    target: String,
    packages: Vec<Package>,
}

impl Pacstrap {
    pub fn new(target: impl Into<String>) -> Result<Self, PacstrapError> {
        let t = target.into();
        if t.trim().is_empty() {
            return Err(PacstrapError::EmptyTarget);
        }
        Ok(Self {
            target: t,
            packages: Vec::new(),
        })
    }

    pub fn add_package(&mut self, package: Package) -> Result<(), PacstrapError> {
        if package.name.trim().is_empty() {
            return Err(PacstrapError::EmptyPackage);
        }
        self.packages.push(package);
        Ok(())
    }

    pub fn list_packages(&self) -> &[Package] {
        &self.packages
    }

    pub fn get_target(&self) -> &str {
        &self.target
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_PACSTRAP_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/pacstrap.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        let j = serde_json::to_string_pretty(&self.packages).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, j).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let packages: Vec<Package> = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
        Ok(Self {
            target: "/mnt".into(),
            packages,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create() {
        let p = Pacstrap::new("/mnt").unwrap();
        assert_eq!(p.get_target(), "/mnt");
        assert_eq!(p.list_packages().len(), 0);
    }

    #[test]
    fn test_empty_target_rejected() {
        assert!(Pacstrap::new("").is_err());
    }

    #[test]
    fn test_add_package() {
        let mut p = Pacstrap::new("/mnt").unwrap();
        p.add_package(Package {
            name: "base".into(),
            version: None,
        })
        .unwrap();
        assert_eq!(p.list_packages().len(), 1);
    }

    #[test]
    fn test_persistence() {
        let mut p = Pacstrap::new("/mnt").unwrap();
        p.add_package(Package {
            name: "base".into(),
            version: None,
        })
        .unwrap();
        let path = PathBuf::from("/tmp/test-pacstrap.json");
        p.save_to(&path).unwrap();
        let p2 = Pacstrap::load_from(&path).unwrap();
        assert_eq!(p2.list_packages().len(), 1);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_whitespace_target_rejected_aaa() {
        // Arrange / Act / Assert
        assert!(matches!(
            Pacstrap::new("   "),
            Err(PacstrapError::EmptyTarget)
        ));
    }

    #[test]
    fn test_empty_package_name_rejected_aaa() {
        // Arrange
        let mut p = Pacstrap::new("/mnt").unwrap();
        let pkg = Package {
            name: "  ".into(),
            version: None,
        };
        // Act / Assert
        assert!(matches!(
            p.add_package(pkg),
            Err(PacstrapError::EmptyPackage)
        ));
    }

    #[test]
    fn test_package_version_preserved_aaa() {
        // Arrange
        let mut p = Pacstrap::new("/mnt").unwrap();
        // Act
        p.add_package(Package {
            name: "linux".into(),
            version: Some("6.1".into()),
        })
        .unwrap();
        // Assert
        assert_eq!(p.list_packages()[0].version.as_deref(), Some("6.1"));
    }

    #[test]
    fn test_save_load_roundtrip_aaa() {
        // Arrange
        let mut p = Pacstrap::new("/mnt").unwrap();
        p.add_package(Package {
            name: "base".into(),
            version: None,
        })
        .unwrap();
        let path =
            std::env::temp_dir().join(format!("sigmaos-test-pacstrap-{}.json", std::process::id()));
        // Act
        p.save_to(&path).unwrap();
        let loaded = Pacstrap::load_from(&path).unwrap();
        std::fs::remove_file(&path).ok();
        // Assert
        assert_eq!(loaded.list_packages().len(), 1);
        assert_eq!(loaded.list_packages()[0].name, "base");
    }
}
