use crate::features::table::app::error::ApplicationError;
use api_contract::ApiError as ApiErrorBody;
use axum::{Json, http::StatusCode, response::IntoResponse};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("autenticação necessária")]
    Unauthorized,
    #[error("permissão insuficiente")]
    Forbidden,
    #[error("internal API error: {0}")]
    Internal(#[source] anyhow::Error),
}

impl ApiError {
    fn status(&self) -> StatusCode {
        match self {
            Self::Validation(_) => StatusCode::BAD_REQUEST,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn public_message(&self) -> String {
        match self {
            Self::Validation(message) | Self::NotFound(message) | Self::Conflict(message) => {
                message.clone()
            }
            Self::Unauthorized => "Entre na sua conta para continuar.".to_owned(),
            Self::Forbidden => "Você não tem permissão para esta ação.".to_owned(),
            Self::Internal(_) => "Ocorreu um erro interno na API.".to_owned(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = self.status();
        let body = Json(ApiErrorBody {
            error: self.public_message(),
        });
        (status, body).into_response()
    }
}

impl From<ApplicationError> for ApiError {
    fn from(error: ApplicationError) -> Self {
        match error {
            ApplicationError::Validation(message) => Self::Validation(message),
            ApplicationError::NotFound(message) => Self::NotFound(message),
            ApplicationError::Conflict(message) => Self::Conflict(message),
            ApplicationError::Internal(source) => Self::Internal(source),
        }
    }
}
