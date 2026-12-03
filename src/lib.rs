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

/// On-disk state format. Versioned so future fields can migrate safely.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct PacstrapState {
    version: u32,
    target: String,
    packages: Vec<Package>,
}

const STATE_VERSION: u32 = 1;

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
        let state = PacstrapState {
            version: STATE_VERSION,
            target: self.target.clone(),
            packages: self.packages.clone(),
        };
        let j = serde_json::to_string_pretty(&state).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Atomic write: temp file in the same directory, then rename, so a
        // crash mid-write cannot leave a truncated state file. Owner-only
        // permissions — state may describe the target system layout.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        // Current format: {"version":N,"target":...,"packages":[...]}
        if let Ok(state) = serde_json::from_str::<PacstrapState>(&txt) {
            if state.version != STATE_VERSION {
                return Err(format!(
                    "unsupported pacstrap state version {} (expected {})",
                    state.version, STATE_VERSION
                ));
            }
            return Ok(Self {
                target: state.target,
                packages: state.packages,
            });
        }
        // Legacy format: bare package array (no target recorded). Restore
        // with the conventional /mnt default rather than failing.
        let packages: Vec<Package> =
            serde_json::from_str(&txt).map_err(|e| format!("invalid pacstrap state: {e}"))?;
        Ok(Self {
            target: "/mnt".into(),
            packages,
        })
    }

    /// Seed the target's pacman localdb from the host's, mirroring
    /// upstream pacstrap which copies the host package database into
    /// the new system before installing base packages.
    pub fn seed_localdb(target: &str) -> Result<PathBuf, PacstrapError> {
        let host_localdb = std::env::var_os("SIGMAOS_LOCALDB")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/pacman/local"));
        let dst = PathBuf::from(target).join("var/lib/sigmaos/pacman/local");
        if !host_localdb.is_dir() {
            return Ok(dst); // nothing to seed; pacman init will create it
        }
        copy_dir_all(&host_localdb, &dst).map_err(|_| PacstrapError::EmptyTarget)?;
        Ok(dst)
    }

    /// Install configured packages into `target` via
    /// `sigmaos-pacman install --root <target>`, recording them in the
    /// target's own localdb. Returns the number of packages installed.
    pub fn install_packages(target: &str) -> Result<usize, String> {
        let path = Self::state_path();
        if !path.exists() {
            return Err("no pacstrap state — run `create <target>` first".into());
        }
        let spec = Self::load_from(&path).map_err(|e| e.to_string())?;
        // Empty target means "use the state's recorded target".
        let target = if target.is_empty() {
            spec.get_target().to_string()
        } else {
            target.to_string()
        };
        let localdb = Self::seed_localdb(&target).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&localdb).map_err(|e| e.to_string())?;

        let pacman = std::env::var_os("SIGMAOS_PACMAN")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("sigmaos-pacman"));
        let mut installed = 0usize;
        for pkg in spec.list_packages() {
            let status = std::process::Command::new(&pacman)
                .arg("install")
                .arg("--root")
                .arg(&target)
                .arg("--needed")
                .arg(&pkg.name)
                .env("SIGMAOS_LOCALDB", &localdb)
                .status()
                .map_err(|e| format!("cannot run {}: {e}", pacman.display()))?;
            if status.success() {
                installed += 1;
            } else {
                return Err(format!("failed to install {}", pkg.name));
            }
        }
        Ok(installed)
    }
}

/// Recursively copy a directory tree.
fn copy_dir_all(src: &PathBuf, dst: &PathBuf) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &to)?;
        } else {
            std::fs::copy(entry.path(), &to)?;
        }
    }
    Ok(())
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

    #[test]
    fn test_save_load_preserves_target_aaa() {
        // Arrange — non-default target must survive the round trip.
        let mut p = Pacstrap::new("/mnt/archinstall").unwrap();
        p.add_package(Package {
            name: "base".into(),
            version: None,
        })
        .unwrap();
        let path = std::env::temp_dir().join(format!(
            "sigmaos-test-pacstrap-tgt-{}.json",
            std::process::id()
        ));
        // Act
        p.save_to(&path).unwrap();
        let loaded = Pacstrap::load_from(&path).unwrap();
        std::fs::remove_file(&path).ok();
        // Assert
        assert_eq!(loaded.get_target(), "/mnt/archinstall");
        assert_eq!(loaded.list_packages().len(), 1);
    }

    #[test]
    fn test_load_legacy_bare_array_aaa() {
        // Arrange — pre-versioning state files were a bare package array.
        let path = std::env::temp_dir().join(format!(
            "sigmaos-test-pacstrap-legacy-{}.json",
            std::process::id()
        ));
        std::fs::write(&path, r#"[{"name":"base","version":null}]"#).unwrap();
        // Act
        let loaded = Pacstrap::load_from(&path).unwrap();
        std::fs::remove_file(&path).ok();
        // Assert — legacy files carry no target; /mnt is the documented default.
        assert_eq!(loaded.get_target(), "/mnt");
        assert_eq!(loaded.list_packages()[0].name, "base");
    }

    #[cfg(unix)]
    #[test]
    fn test_state_file_owner_only_permissions_aaa() {
        // Arrange
        let p = Pacstrap::new("/mnt").unwrap();
        let path = std::env::temp_dir().join(format!(
            "sigmaos-test-pacstrap-mode-{}.json",
            std::process::id()
        ));
        // Act
        p.save_to(&path).unwrap();
        // Assert — state files must not be world-readable.
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        std::fs::remove_file(&path).ok();
        assert_eq!(mode, 0o600);
        // No stray temp file may remain after the atomic rename.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        assert!(!PathBuf::from(tmp).exists());
    }

    #[test]
    fn test_seed_localdb_copies_host_db() {
        // Arrange: fake host localdb + target root under tempdir.
        let base = std::env::temp_dir().join(format!("pacstrap-test-{}", std::process::id()));
        let host = base.join("host-local");
        let target = base.join("target");
        std::fs::create_dir_all(host.join("foo")).unwrap();
        std::fs::write(host.join("foo/desc"), "%NAME%\nfoo\n").unwrap();
        std::fs::create_dir_all(&target).unwrap();
        // SAFETY-FREE env override scoped to this test; tests run in
        // the same process so restore afterwards.
        std::env::set_var("SIGMAOS_LOCALDB", &host);
        // Act
        let dst = Pacstrap::seed_localdb(target.to_str().unwrap()).unwrap();
        std::env::remove_var("SIGMAOS_LOCALDB");
        // Assert
        assert!(dst.join("foo/desc").exists());
        std::fs::remove_dir_all(&base).ok();
    }
}
