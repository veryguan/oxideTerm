// Copyright (C) 2026 AnalyseDeCircuit
// SPDX-License-Identifier: GPL-3.0-only

use std::{
    fs::{File, OpenOptions},
    path::PathBuf,
};

use fs2::FileExt;
use parking_lot::RwLock;

use crate::{PORTABLE_SSH_DIRNAME, PortableError, portable_info};

static PORTABLE_INSTANCE_LOCK: std::sync::LazyLock<RwLock<Option<PortableInstanceLock>>> =
    std::sync::LazyLock::new(|| RwLock::new(None));

#[derive(Debug)]
struct PortableInstanceLock {
    _file: File,
}

pub fn portable_instance_lock_path() -> Result<Option<PathBuf>, PortableError> {
    let info = portable_info()?;
    Ok(info.is_portable.then(|| info.instance_lock_path.clone()))
}

pub fn acquire_portable_instance_lock() -> Result<(), PortableError> {
    let info = portable_info()?;
    if !info.is_portable {
        return Ok(());
    }

    if PORTABLE_INSTANCE_LOCK.read().is_some() {
        return Ok(());
    }

    ensure_portable_user_directories(&info.data_dir).map_err(|source| {
        PortableError::PortableDataDirectory {
            path: info.data_dir.clone(),
            source,
        }
    })?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&info.instance_lock_path)
        .map_err(PortableError::InstanceLockIo)?;

    match file.try_lock_exclusive() {
        Ok(()) => {
            *PORTABLE_INSTANCE_LOCK.write() = Some(PortableInstanceLock { _file: file });
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
            Err(PortableError::InstanceLocked(info.data_dir.clone()))
        }
        Err(error) => Err(PortableError::InstanceLockIo(error)),
    }
}

fn ensure_portable_user_directories(data_dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(data_dir)?;
    // Ensure the portable SSH directory exists under the portable root so
    // SSH configs, keys, and known_hosts stay self-contained.
    std::fs::create_dir_all(data_dir.join(PORTABLE_SSH_DIRNAME))
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    #[test]
    fn portable_startup_creates_the_ssh_directory() {
        let temp = tempdir().unwrap();
        let data_dir = temp.path().join("portable-data");

        ensure_portable_user_directories(&data_dir).unwrap();

        assert!(data_dir.join(PORTABLE_SSH_DIRNAME).is_dir());
    }
}
