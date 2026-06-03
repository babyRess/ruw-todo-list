use ruw::prelude::*;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn validate_title(title: &str) -> ApiResult<()> {
    if title.trim().is_empty() {
        Err(ApiError::ValidationFailed)
    } else {
        Ok(())
    }
}

pub fn normalize_text(value: String) -> String {
    value.trim().to_owned()
}

pub fn normalize_optional_text(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let trimmed = normalize_text(value);
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

pub fn now_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}
