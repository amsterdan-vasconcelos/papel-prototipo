use anyhow::{Result, anyhow};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn valid_email(value: String) -> Result<String> {
    let value = value.trim().to_lowercase();
    let valid = value
        .split_once('@')
        .is_some_and(|(local, host)| !local.is_empty() && host.contains('.'));
    if !valid || value.len() > 254 {
        return Err(anyhow!("email inválido"));
    }
    Ok(value)
}
pub(super) fn digest(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}
pub(super) fn now() -> Result<i64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64)
}
