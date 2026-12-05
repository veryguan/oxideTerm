// Copyright (C) 2026 AnalyseDeCircuit
// SPDX-License-Identifier: GPL-3.0-only

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use serde::{Deserialize, Serialize};

pub const PORTABLE_MARKER_FILENAME: &str = "portable";
pub const PORTABLE_CONFIG_FILENAME: &str = "portable.json";
pub const PORTABLE_DEFAULT_DATA_DIRNAME: &str = ".";
pub const PORTABLE_DIR_ENV_VAR: &str = "OXIDETERM_PORTABLE_DIR";
pub const PORTABLE_KEYSTORE_FILENAME: &str = "keystore.vault";
pub const PORTABLE_SKILLS_DIRNAME: &str = "skills";
pub const PORTABLE_SSH_DIRNAME: &str = ".ssh";
pub(crate) const PORTABLE_INSTANCE_LOCK_FILENAME: &str = ".portable.lock";

static PORTABLE_INFO: OnceLock<PortableInfo> = OnceLock::new();
static PORTABLE_DIR_OVERRIDE: OnceLock<PathBuf> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PortableActivationKind {
    Disabled,
    Marker,
    Config,
    CustomDir,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PortableHostKind {
    ExecutableDir,
    MacAppSibling,
    MacAppBundle,
    LinuxAppImageDir,
}

#[derive(Debug, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct PortableConfigFile {
    #[serde(default)]
    enabled: Option<bool>,
    #[serde(default, alias = "data_dir", skip_serializing_if = "Option::is_none")]
    data_dir: Option<String>,
}

#[derive(Debug, Clone)]
struct PortableCandidate {
    host_kind: PortableHostKind,
    host_dir: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortableInfo {
    pub is_portable: bool,
    pub activation: PortableActivationKind,
    pub host_kind: PortableHostKind,
    pub exe_dir: PathBuf,
    pub host_dir: PathBuf,
    pub marker_path: PathBuf,
    pub config_path: PathBuf,
    pub data_dir: PathBuf,
    pub instance_lock_path: PathBuf,
    pub keystore_path: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum PortableError {
    #[error("Failed to determine current executable path: {0}")]
    CurrentExe(#[source] std::io::Error),

    #[error("Executable path has no parent directory: {0}")]
    MissingExeParent(PathBuf),

    #[error("Failed to read portable.json: {0}")]
    PortableConfig(#[source] std::io::Error),

    #[error("Failed to parse portable.json: {0}")]
    PortableConfigJson(#[from] serde_json::Error),

    #[error("portable.json dataDir must be a non-empty directory path: {0}")]
    InvalidPortableDataDir(String),

    #[error("Portable instance is already running for data dir: {0}")]
    InstanceLocked(PathBuf),

    #[error("Failed to initialize portable data directory {path}: {source}")]
    PortableDataDirectory {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Failed to create portable instance lock: {0}")]
    InstanceLockIo(#[source] std::io::Error),
}

fn resolve_portable_data_dir(base_dir: &Path, value: &str) -> Result<PathBuf, PortableError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(PortableError::InvalidPortableDataDir(value.to_string()));
    }
    if trimmed == "." {
        return Ok(base_dir.to_path_buf());
    }
    let candidate = PathBuf::from(trimmed);
    if candidate.is_absolute() {
        Ok(candidate)
    } else {
        Ok(base_dir.join(candidate))
    }
}

/// Registers an explicit portable directory override (e.g. from CLI arguments)
/// before `initialize_portable_runtime()` resolves process-wide portable state.
pub fn set_portable_dir_override(dir: PathBuf) {
    let _ = PORTABLE_DIR_OVERRIDE.set(dir);
}

/// Persists a custom portable directory into `portable.json` (or resets to the
/// default single directory when `custom_dir` is `None` or matches `host_dir`).
pub fn update_portable_data_dir_config(custom_dir: Option<&Path>) -> Result<PathBuf, PortableError> {
    let info = portable_info()?;
    let config_path = if info.activation == PortableActivationKind::CustomDir {
        info.exe_dir.join(PORTABLE_CONFIG_FILENAME)
    } else {
        info.config_path.clone()
    };
    let data_dir = custom_dir.and_then(|dir| {
        let trimmed = dir.to_string_lossy().trim().to_string();
        if trimmed.is_empty() || dir == info.host_dir {
            None
        } else {
            Some(trimmed)
        }
    });
    let config = PortableConfigFile {
        enabled: Some(true),
        data_dir,
    };
    let payload = serde_json::to_vec_pretty(&config)?;
    std::fs::write(&config_path, payload).map_err(PortableError::PortableConfig)?;
    Ok(config_path)
}

#[cfg(target_os = "macos")]
fn macos_bundle_candidates(exe_path: &Path) -> Vec<PortableCandidate> {
    let mut candidates = Vec::new();
    let mut cursor = exe_path.parent();
    while let Some(dir) = cursor {
        if dir.extension().and_then(|ext| ext.to_str()) == Some("app") {
            if let Some(bundle_parent) = dir.parent() {
                candidates.push(PortableCandidate {
                    host_kind: PortableHostKind::MacAppSibling,
                    host_dir: bundle_parent.to_path_buf(),
                });
            }
            candidates.push(PortableCandidate {
                host_kind: PortableHostKind::MacAppBundle,
                host_dir: dir.to_path_buf(),
            });
            break;
        }
        cursor = dir.parent();
    }
    candidates
}

#[cfg(not(target_os = "macos"))]
fn macos_bundle_candidates(_exe_path: &Path) -> Vec<PortableCandidate> {
    Vec::new()
}

fn portable_candidates(
    exe_path: &Path,
    appimage_path: Option<&Path>,
) -> Result<Vec<PortableCandidate>, PortableError> {
    let exe_dir = exe_path
        .parent()
        .ok_or_else(|| PortableError::MissingExeParent(exe_path.to_path_buf()))?
        .to_path_buf();

    let mut candidates = macos_bundle_candidates(exe_path);

    #[cfg(not(target_os = "linux"))]
    let _ = appimage_path;

    #[cfg(target_os = "linux")]
    {
        if let Some(appimage) = appimage_path {
            if let Some(parent) = appimage.parent() {
                candidates.push(PortableCandidate {
                    host_kind: PortableHostKind::LinuxAppImageDir,
                    host_dir: parent.to_path_buf(),
                });
            }
        }
    }

    candidates.push(PortableCandidate {
        host_kind: PortableHostKind::ExecutableDir,
        host_dir: exe_dir,
    });

    let mut seen = HashSet::new();
    candidates.retain(|candidate| seen.insert(candidate.host_dir.clone()));
    Ok(candidates)
}

fn resolve_candidate_info(
    exe_dir: PathBuf,
    candidate: &PortableCandidate,
) -> Result<PortableInfo, PortableError> {
    let marker_path = candidate.host_dir.join(PORTABLE_MARKER_FILENAME);
    let config_path = candidate.host_dir.join(PORTABLE_CONFIG_FILENAME);
    let mut activation = PortableActivationKind::Disabled;
    // Keep activation source, config path, and data directory in the same
    // directory by default unless portable.json explicitly points elsewhere.
    let mut data_dir = candidate.host_dir.clone();

    if config_path.exists() {
        let config_bytes = std::fs::read(&config_path).map_err(PortableError::PortableConfig)?;
        let portable_config: PortableConfigFile = serde_json::from_slice(&config_bytes)?;
        if portable_config.enabled.unwrap_or(true) {
            activation = PortableActivationKind::Config;
            if let Some(configured_dir) = portable_config.data_dir.as_deref() {
                data_dir = resolve_portable_data_dir(&candidate.host_dir, configured_dir)?;
            }
        }
    } else if is_portable_marker_file(&marker_path) {
        activation = PortableActivationKind::Marker;
    }

    let is_portable = activation != PortableActivationKind::Disabled;
    let effective_root = if is_portable {
        data_dir.clone()
    } else {
        candidate.host_dir.clone()
    };
    Ok(PortableInfo {
        is_portable,
        activation,
        host_kind: candidate.host_kind,
        exe_dir,
        host_dir: effective_root,
        marker_path,
        config_path,
        instance_lock_path: data_dir.join(PORTABLE_INSTANCE_LOCK_FILENAME),
        keystore_path: data_dir.join(PORTABLE_KEYSTORE_FILENAME),
        data_dir,
    })
}

fn is_portable_marker_file(marker_path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(marker_path) else {
        return false;
    };
    // Regression guard for GitHub #143: Linux packages may install an unrelated
    // executable named `portable` beside `oxideterm` under a shared bin dir.
    // Only an intentionally-created empty marker enables portable mode.
    metadata.is_file() && metadata.len() == 0
}

pub fn detect_portable_info_from_exe(exe_path: &Path) -> Result<PortableInfo, PortableError> {
    let appimage_path = std::env::var_os("APPIMAGE").map(PathBuf::from);
    let override_dir = PORTABLE_DIR_OVERRIDE.get().cloned().or_else(|| {
        std::env::var_os(PORTABLE_DIR_ENV_VAR)
            .map(PathBuf::from)
            .filter(|dir| !dir.as_os_str().is_empty())
    });
    detect_portable_info_from_exe_with_override(
        exe_path,
        appimage_path.as_deref(),
        override_dir.as_deref(),
    )
}

pub fn detect_portable_info_from_exe_with_appimage(
    exe_path: &Path,
    appimage_path: Option<&Path>,
) -> Result<PortableInfo, PortableError> {
    detect_portable_info_from_exe_with_override(exe_path, appimage_path, None)
}

pub fn detect_portable_info_from_exe_with_override(
    exe_path: &Path,
    appimage_path: Option<&Path>,
    override_dir: Option<&Path>,
) -> Result<PortableInfo, PortableError> {
    let exe_dir = exe_path
        .parent()
        .ok_or_else(|| PortableError::MissingExeParent(exe_path.to_path_buf()))?
        .to_path_buf();

    if let Some(dir) = override_dir {
        let resolved_dir = if dir.is_absolute() {
            dir.to_path_buf()
        } else {
            exe_dir.join(dir)
        };
        return Ok(PortableInfo {
            is_portable: true,
            activation: PortableActivationKind::CustomDir,
            host_kind: PortableHostKind::ExecutableDir,
            exe_dir,
            host_dir: resolved_dir.clone(),
            marker_path: resolved_dir.join(PORTABLE_MARKER_FILENAME),
            config_path: resolved_dir.join(PORTABLE_CONFIG_FILENAME),
            instance_lock_path: resolved_dir.join(PORTABLE_INSTANCE_LOCK_FILENAME),
            keystore_path: resolved_dir.join(PORTABLE_KEYSTORE_FILENAME),
            data_dir: resolved_dir,
        });
    }

    let candidates = portable_candidates(exe_path, appimage_path)?;

    let mut first_disabled = None;
    for candidate in candidates {
        let info = resolve_candidate_info(exe_dir.clone(), &candidate)?;
        if info.is_portable {
            return Ok(info);
        }
        if first_disabled.is_none() {
            first_disabled = Some(info);
        }
    }

    first_disabled.ok_or_else(|| PortableError::MissingExeParent(exe_path.to_path_buf()))
}

pub fn portable_info() -> Result<&'static PortableInfo, PortableError> {
    if let Some(info) = PORTABLE_INFO.get() {
        return Ok(info);
    }

    let exe_path = std::env::current_exe().map_err(PortableError::CurrentExe)?;
    let detected = detect_portable_info_from_exe(&exe_path)?;
    Ok(PORTABLE_INFO.get_or_init(|| detected))
}

pub fn is_portable_mode() -> Result<bool, PortableError> {
    Ok(portable_info()?.is_portable)
}

pub fn portable_data_dir() -> Result<Option<PathBuf>, PortableError> {
    let info = portable_info()?;
    Ok(info.is_portable.then(|| info.data_dir.clone()))
}

pub fn portable_ssh_dir() -> Result<Option<PathBuf>, PortableError> {
    let info = portable_info()?;
    // Keep SSH config, keys, and known_hosts inside the portable directory.
    Ok(info
        .is_portable
        .then(|| info.data_dir.join(PORTABLE_SSH_DIRNAME)))
}

pub fn portable_skills_dir() -> Result<Option<PathBuf>, PortableError> {
    let info = portable_info()?;
    // Skills are user-owned portable data. Keeping them below dataDir ensures
    // application updates never replace them with packaged program files.
    Ok(info
        .is_portable
        .then(|| info.data_dir.join(PORTABLE_SKILLS_DIRNAME)))
}

pub fn portable_keystore_file_path() -> Result<Option<PathBuf>, PortableError> {
    let info = portable_info()?;
    Ok(info.is_portable.then(|| info.keystore_path.clone()))
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    #[test]
    fn marker_enables_portable_mode_for_executable_dir() {
        let temp = tempdir().unwrap();
        let exe_path = temp.path().join("OxideTerm.exe");
        std::fs::write(&exe_path, b"").unwrap();
        std::fs::write(temp.path().join(PORTABLE_MARKER_FILENAME), b"").unwrap();

        let info = detect_portable_info_from_exe_with_override(&exe_path, None, None).unwrap();

        assert!(info.is_portable);
        assert_eq!(info.activation, PortableActivationKind::Marker);
        assert_eq!(info.host_kind, PortableHostKind::ExecutableDir);
        assert_eq!(info.exe_dir, temp.path());
        assert_eq!(info.host_dir, temp.path());
        assert_eq!(info.marker_path, temp.path().join(PORTABLE_MARKER_FILENAME));
        assert_eq!(info.config_path, temp.path().join(PORTABLE_CONFIG_FILENAME));
        assert_eq!(info.data_dir, temp.path());
    }

    #[test]
    fn issue_143_portable_binary_name_does_not_enable_portable_mode() {
        let temp = tempdir().unwrap();
        let exe_path = temp.path().join("oxideterm");
        std::fs::write(&exe_path, b"").unwrap();
        std::fs::write(temp.path().join(PORTABLE_MARKER_FILENAME), b"\x7fELF...").unwrap();

        let info = detect_portable_info_from_exe_with_override(&exe_path, None, None).unwrap();

        assert!(!info.is_portable);
        assert_eq!(info.activation, PortableActivationKind::Disabled);
        assert_eq!(info.host_kind, PortableHostKind::ExecutableDir);
    }

    #[test]
    fn portable_json_enables_portable_and_custom_data_dir() {
        let temp = tempdir().unwrap();
        let exe_path = temp.path().join("OxideTerm");
        std::fs::write(&exe_path, b"").unwrap();
        std::fs::write(
            temp.path().join(PORTABLE_CONFIG_FILENAME),
            br#"{"enabled":true,"dataDir":"portable-store"}"#,
        )
        .unwrap();

        let info = detect_portable_info_from_exe_with_override(&exe_path, None, None).unwrap();

        assert!(info.is_portable);
        assert_eq!(info.activation, PortableActivationKind::Config);
        assert_eq!(info.data_dir, temp.path().join("portable-store"));
        assert_eq!(
            info.keystore_path,
            temp.path()
                .join("portable-store")
                .join(PORTABLE_KEYSTORE_FILENAME)
        );
    }

    #[test]
    fn portable_json_accepts_absolute_and_rejects_empty_data_dir() {
        let temp = tempdir().unwrap();
        let custom = tempdir().unwrap();
        let exe_path = temp.path().join("OxideTerm");
        std::fs::write(&exe_path, b"").unwrap();
        std::fs::write(
            temp.path().join(PORTABLE_CONFIG_FILENAME),
            serde_json::json!({
                "enabled": true,
                "dataDir": custom.path().to_string_lossy(),
            })
            .to_string(),
        )
        .unwrap();

        let info = detect_portable_info_from_exe_with_override(&exe_path, None, None).unwrap();
        assert!(info.is_portable);
        assert_eq!(info.data_dir, custom.path());

        std::fs::write(
            temp.path().join(PORTABLE_CONFIG_FILENAME),
            br#"{"enabled":true,"dataDir":"   "}"#,
        )
        .unwrap();
        let error = detect_portable_info_from_exe_with_override(&exe_path, None, None).unwrap_err();
        assert!(matches!(error, PortableError::InvalidPortableDataDir(_)));
    }

    #[test]
    fn override_dir_unifies_activation_config_and_data_dir() {
        let temp = tempdir().unwrap();
        let custom = tempdir().unwrap();
        let exe_path = temp.path().join("OxideTerm");
        std::fs::write(&exe_path, b"").unwrap();

        let info =
            detect_portable_info_from_exe_with_override(&exe_path, None, Some(custom.path()))
                .unwrap();

        assert!(info.is_portable);
        assert_eq!(info.activation, PortableActivationKind::CustomDir);
        assert_eq!(info.host_dir, custom.path());
        assert_eq!(info.data_dir, custom.path());
        assert_eq!(info.config_path, custom.path().join(PORTABLE_CONFIG_FILENAME));
        assert_eq!(info.marker_path, custom.path().join(PORTABLE_MARKER_FILENAME));
    }

    #[test]
    fn disabled_portable_json_takes_precedence_over_marker() {
        let temp = tempdir().unwrap();
        let exe_path = temp.path().join("OxideTerm");
        std::fs::write(&exe_path, b"").unwrap();
        std::fs::write(temp.path().join(PORTABLE_MARKER_FILENAME), b"").unwrap();
        std::fs::write(
            temp.path().join(PORTABLE_CONFIG_FILENAME),
            br#"{"enabled":false}"#,
        )
        .unwrap();

        let info = detect_portable_info_from_exe_with_override(&exe_path, None, None).unwrap();

        assert!(!info.is_portable);
        assert_eq!(info.activation, PortableActivationKind::Disabled);
    }
}
