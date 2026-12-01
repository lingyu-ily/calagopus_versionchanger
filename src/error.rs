use axum::http::StatusCode;
use serde::Serialize;
use shared::response::ApiResponse;
use utoipa::ToSchema;

#[derive(Debug, Clone)]
pub struct Error {
    pub code: &'static str,
    pub status: StatusCode,
    pub en: String,
    pub zh: String,
    pub may_be_partial: bool,
    pub failed_step: Option<usize>,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    pub errors: Vec<String>,
    pub code: String,
    pub may_be_partial: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_step: Option<usize>,
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn new(
        status: StatusCode,
        code: &'static str,
        en: impl Into<String>,
        zh: impl Into<String>,
    ) -> Self {
        Self {
            code,
            status,
            en: en.into(),
            zh: zh.into(),
            may_be_partial: false,
            failed_step: None,
        }
    }
    pub fn bad(code: &'static str, en: impl Into<String>, zh: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, en, zh)
    }
    pub fn forbidden(code: &'static str, en: impl Into<String>, zh: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, code, en, zh)
    }
    pub fn upstream(en: impl Into<String>, zh: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_GATEWAY, "mcjars", en, zh)
    }
    pub fn partial(mut self, step: usize) -> Self {
        self.may_be_partial = true;
        self.failed_step = Some(step);
        self
    }
    pub fn message(&self, language: &str) -> String {
        if language == "en" { &self.en } else { &self.zh }.clone()
    }
    pub fn response(self, language: &str) -> ApiResponse {
        let body = ErrorBody {
            errors: vec![self.message(language)],
            code: self.code.into(),
            may_be_partial: self.may_be_partial,
            failed_step: self.failed_step,
        };
        ApiResponse::new_serialized(body).with_status(self.status)
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.en)
    }
}
impl std::error::Error for Error {}

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(%error, "Version Changer database operation failed");
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "database",
            "Database operation failed. Check the panel log.",
            "資料庫操作失敗，請檢查面板記錄。",
        )
    }
}
