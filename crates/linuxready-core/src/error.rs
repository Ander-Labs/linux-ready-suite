use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidInput,
    Unsupported,
    PermissionDenied,
    Storage,
    Cancelled,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicError {
    pub code: ErrorCode,
    pub message_key: String,
    pub retryable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capability: Option<Capability>,
}

impl PublicError {
    pub fn invalid_input(message_key: impl Into<String>) -> Self {
        Self {
            code: ErrorCode::InvalidInput,
            message_key: message_key.into(),
            retryable: false,
            capability: None,
        }
    }
}

use crate::Capability;
