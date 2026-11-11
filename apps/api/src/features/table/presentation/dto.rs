use anyhow::Error;
use serde::{Serialize, de::DeserializeOwned};

use crate::error::ApiError;

pub(super) fn transfer<From: Serialize, To: DeserializeOwned>(value: From) -> Result<To, ApiError> {
    let encoded = serde_json::to_vec(&value)
        .map_err(Error::from)
        .map_err(ApiError::Internal)?;
    serde_json::from_slice(&encoded)
        .map_err(Error::from)
        .map_err(ApiError::Internal)
}
