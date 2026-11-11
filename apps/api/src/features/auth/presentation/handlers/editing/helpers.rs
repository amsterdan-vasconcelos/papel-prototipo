use crate::error::ApiError;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

pub(super) fn kind(kind: &str) -> Result<&str, ApiError> {
    ["table", "document"]
        .contains(&kind)
        .then_some(kind)
        .ok_or_else(|| ApiError::NotFound("arquivo não encontrado".into()))
}
