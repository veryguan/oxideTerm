use std::path::PathBuf;

pub(crate) fn default_ssh_dir() -> PathBuf {
    if let Ok(Some(ssh_dir)) = oxideterm_portable_runtime::portable_ssh_dir() {
        return ssh_dir;
    }

    user_ssh_dir()
}

pub(crate) fn user_ssh_dir() -> PathBuf {
    local_home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".ssh")
}

pub(crate) fn expand_home_path(value: &str) -> String {
    if let Ok(Some(portable_ssh)) = oxideterm_portable_runtime::portable_ssh_dir() {
        if value == "~/.ssh" || value == "~\\.ssh" {
            return portable_ssh.display().to_string();
        }
        if let Some(rest) = value
            .strip_prefix("~/.ssh/")
            .or_else(|| value.strip_prefix("~/.ssh\\"))
            .or_else(|| value.strip_prefix("~\\.ssh\\"))
            .or_else(|| value.strip_prefix("~\\.ssh/"))
        {
            return portable_ssh.join(rest).display().to_string();
        }
    }
    if let Some(rest) = value.strip_prefix("~/")
        && let Some(home) = local_home_dir()
    {
        return home.join(rest).display().to_string();
    }
    value.to_string()
}

fn local_home_dir() -> Option<PathBuf> {
    // Prefer the platform profile directory so Windows is not steered by a
    // shell-provided HOME value from MSYS, Git Bash, or the packaging host.
    dirs::home_dir().or_else(|| std::env::var_os("HOME").map(PathBuf::from))
}
