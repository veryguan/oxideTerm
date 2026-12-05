use std::{collections::HashMap, sync::{Arc, LazyLock}};

use anyhow::{Context, Result, anyhow};
use oxideterm_portable_runtime::{
    is_portable_mode,
    keystore::{self as portable_keystore, PortableKeystoreError},
};
use oxideterm_secret_store::NativeSecretStore;
use parking_lot::RwLock;
use regex::Regex;
use serde_json::Value;
use zeroize::Zeroizing;

const KEYCHAIN_SERVICE: &str = "com.oxideterm.ai";
const REDACTED: &str = "[REDACTED]";

#[derive(Clone)]
pub(in crate::workspace) struct WorkspaceSecretStore {
    service: String,
    cache: Arc<RwLock<HashMap<String, Zeroizing<String>>>>,
}

impl Default for WorkspaceSecretStore {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkspaceSecretStore {
    pub(in crate::workspace) fn new() -> Self {
        Self {
            service: KEYCHAIN_SERVICE.to_string(),
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub(in crate::workspace) fn store_provider_key(
        &self,
        account: &str,
        value: Zeroizing<String>,
    ) -> Result<()> {
        if value.is_empty() {
            return self.delete_provider_key(account);
        }
        if is_portable_mode().context("failed to detect portable runtime mode")? {
            portable_keystore::store_secret(&self.service, account, value.as_str())
                .map_err(|error| anyhow!("failed to store portable secret: {error}"))?;
        } else {
            NativeSecretStore::new(&self.service)
                .store(account, value.as_str())
                .context("failed to store secret in native keychain")?;
        }
        self.cache.write().insert(account.to_string(), value);
        Ok(())
    }

    pub(in crate::workspace) fn get_provider_key(
        &self,
        account: &str,
    ) -> Result<Option<Zeroizing<String>>> {
        if let Some(cached) = self.cache.read().get(account) {
            return Ok(Some(Zeroizing::new(cached.to_string())));
        }
        let secret = if is_portable_mode().context("failed to detect portable runtime mode")? {
            match portable_keystore::get_secret(&self.service, account) {
                Ok(secret) => Some(secret),
                Err(PortableKeystoreError::NotFound(_)) => None,
                Err(error) => return Err(anyhow!("failed to read portable secret: {error}")),
            }
        } else {
            NativeSecretStore::new(&self.service)
                .get(account)
                .context("failed to read secret from native keychain")?
        };
        if let Some(secret) = secret.as_ref() {
            self.cache
                .write()
                .insert(account.to_string(), Zeroizing::new(secret.to_string()));
        }
        Ok(secret)
    }

    pub(in crate::workspace) fn get_provider_keys(
        &self,
        accounts: &[String],
    ) -> Result<Vec<(String, Zeroizing<String>)>> {
        let mut results = Vec::new();
        for account in accounts {
            if let Some(secret) = self.get_provider_key(account)? {
                results.push((account.clone(), secret));
            }
        }
        Ok(results)
    }

    pub(in crate::workspace) fn delete_provider_key(&self, account: &str) -> Result<()> {
        if is_portable_mode().context("failed to detect portable runtime mode")? {
            portable_keystore::delete_secret(&self.service, account)
                .map_err(|error| anyhow!("failed to delete portable secret: {error}"))?;
        } else {
            NativeSecretStore::new(&self.service)
                .delete(account)
                .context("failed to delete secret from native keychain")?;
        }
        self.cache.write().remove(account);
        Ok(())
    }

    pub(in crate::workspace) fn has_provider_key(&self, account: &str) -> bool {
        if self.cache.read().contains_key(account) {
            return true;
        }
        if is_portable_mode().unwrap_or(false) {
            portable_keystore::secret_exists(&self.service, account).unwrap_or(false)
        } else {
            NativeSecretStore::new(&self.service)
                .exists(account)
                .unwrap_or(false)
        }
    }

    pub(in crate::workspace) fn register_sync_account(&self, _account: &str) -> Result<()> {
        Ok(())
    }
}

static PRIVATE_KEY_BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"-----BEGIN\s+(?:RSA\s+|EC\s+|DSA\s+|OPENSSH\s+)?PRIVATE\s+KEY-----[\s\S]*?-----END\s+(?:RSA\s+|EC\s+|DSA\s+|OPENSSH\s+)?PRIVATE\s+KEY-----",
    )
    .unwrap()
});
static EXPORT_SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(export\s+\w*(?:SECRET|TOKEN|PASSWORD|PASSWD|KEY|CREDENTIAL|AUTH)[A-Z_]*\s*=\s*).+",
    )
    .unwrap()
});
static KEY_VALUE_SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\b(\w*(?:SECRET|_KEY|TOKEN|PASSWORD|PASSWD|CREDENTIAL|AUTH_TOKEN|API_KEY|APIKEY|ACCESS_KEY|PRIVATE_KEY)\s*[=:]\s*)(?:"[^"\n]{8,}"|'[^'\n]{8,}'|[^\s'";\n,)}{]{8,})"#,
    )
    .unwrap()
});
static JSON_DOUBLE_QUOTED_SECRET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)("[^"]*(?:secret|_key|token|password|passwd|credential|auth_token|api_key|apikey|access_key|private_key)"\s*:\s*")[^"\n]{8,}(")"#,
    )
    .unwrap()
});
static AUTH_HEADER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b((?:Authorization|Proxy-Authorization)\s*:\s*(?:Bearer|Basic|Token|Digest)\s+)\S+",
    )
    .unwrap()
});
static AWS_KEY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bAKIA[0-9A-Z]{16}\b").unwrap());
static VENDOR_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-proj-[A-Za-z0-9]{20,}|sk-ant-[A-Za-z0-9]{20,}|sk_(?:live|test)_[A-Za-z0-9]{10,}|pk_(?:live|test)_[A-Za-z0-9]{10,}|rk_(?:live|test)_[A-Za-z0-9]{10,}|xox[bpoas]-[A-Za-z0-9\-]{10,})\b",
    )
    .unwrap()
});
static CONNECTION_PASSWORD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)((?:postgres|mysql|mongodb|redis|amqp|mssql|sqlite|mariadb|cockroachdb)://[^:\s]+:)([^@\s]+)(@)")
        .unwrap()
});

pub(in crate::workspace) fn redact_sensitive_text(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut result = text.to_string();
    result = PRIVATE_KEY_BLOCK
        .replace_all(
            &result,
            format!("-----BEGIN PRIVATE KEY-----\n{REDACTED}\n-----END PRIVATE KEY-----"),
        )
        .into_owned();
    result = EXPORT_SECRET
        .replace_all(&result, format!("${{1}}{REDACTED}"))
        .into_owned();
    result = KEY_VALUE_SECRET
        .replace_all(&result, format!("${{1}}{REDACTED}"))
        .into_owned();
    result = JSON_DOUBLE_QUOTED_SECRET
        .replace_all(&result, format!("${{1}}{REDACTED}${{2}}"))
        .into_owned();
    result = AUTH_HEADER
        .replace_all(&result, format!("${{1}}{REDACTED}"))
        .into_owned();
    result = AWS_KEY.replace_all(&result, REDACTED).into_owned();
    result = VENDOR_TOKEN.replace_all(&result, REDACTED).into_owned();
    CONNECTION_PASSWORD
        .replace_all(&result, format!("${{1}}{REDACTED}${{3}}"))
        .into_owned()
}

pub(in crate::workspace) fn redact_sensitive_json(value: &Value) -> Value {
    match value {
        Value::Object(object) => Value::Object(
            object
                .iter()
                .map(|(key, val)| {
                    let lower = key.to_ascii_lowercase();
                    let sensitive_key = lower.contains("secret")
                        || lower.contains("password")
                        || lower.contains("passwd")
                        || lower.contains("token")
                        || lower.contains("api_key")
                        || lower.contains("apikey")
                        || lower.contains("private_key")
                        || lower.contains("credential");
                    let sanitized = if val.is_string() && sensitive_key {
                        Value::String(REDACTED.to_string())
                    } else {
                        redact_sensitive_json(val)
                    };
                    (key.clone(), sanitized)
                })
                .collect(),
        ),
        Value::Array(values) => Value::Array(values.iter().map(redact_sensitive_json).collect()),
        Value::String(text) => Value::String(redact_sensitive_text(text)),
        other => other.clone(),
    }
}

pub(in crate::workspace) fn infer_terminal_cwd(buffer: &str) -> Option<String> {
    buffer.lines().rev().take(10).find_map(|line| {
        let after_colon = line.split_once(':')?.1;
        for token in after_colon.split_whitespace() {
            let cleaned =
                token.trim_matches(|ch: char| matches!(ch, '$' | '#' | '>' | ')' | ']' | '"' | '\''));
            if cleaned.starts_with('/') || cleaned.starts_with('~') {
                return Some(cleaned.to_string());
            }
        }
        None
    })
}
