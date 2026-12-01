use crate::{
    error::{Error, Result},
    models::{BuildsResponse, LookupResponse, TypesResponse, VersionsResponse},
    settings::Settings,
};
use serde::{Serialize, de::DeserializeOwned};
use shared::State;
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    time::Duration,
};

const FIELDS: &str = "id,type,projectVersionId,versionId,buildNumber,experimental,created";
const TYPES_CACHE_TTL: u64 = 300;
const BUILDS_CACHE_TTL: u64 = 120;

#[derive(Clone)]
pub struct McJars {
    state: State,
    settings: Settings,
    client: reqwest::Client,
    cache_scope: u64,
}

impl McJars {
    pub fn new(state: State, settings: Settings) -> Result<Self> {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .user_agent(concat!(
                "Calagopus Version Changer/",
                env!("CARGO_PKG_VERSION")
            ))
            .build()
            .map_err(|error| {
                Error::upstream(
                    format!("Could not create MCJars client: {error}"),
                    format!("無法建立 MCJars 用戶端：{error}"),
                )
            })?;
        let mut hasher = DefaultHasher::new();
        settings.api_base_url.hash(&mut hasher);
        settings.api_key.hash(&mut hasher);
        settings.allowed_types.hash(&mut hasher);
        let cache_scope = hasher.finish();
        Ok(Self {
            state,
            settings,
            client,
            cache_scope,
        })
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let request = self
            .client
            .request(method, format!("{}{}", self.settings.api_base_url, path));
        if self.settings.api_key.is_empty() {
            request
        } else {
            request.header(reqwest::header::AUTHORIZATION, &self.settings.api_key)
        }
    }

    async fn send<T: DeserializeOwned>(&self, request: reqwest::RequestBuilder) -> Result<T> {
        let response = request.send().await.map_err(|error| {
            Error::upstream(
                format!("MCJars request failed: {error}"),
                format!("MCJars 請求失敗：{error}"),
            )
        })?;
        let status = response.status();
        if !status.is_success() {
            let details = response.text().await.unwrap_or_default();
            let details = details.chars().take(300).collect::<String>();
            return Err(Error::upstream(
                format!("MCJars returned {status}: {details}"),
                format!("MCJars 回傳 {status}：{details}"),
            ));
        }
        response.json::<T>().await.map_err(|error| {
            Error::upstream(
                format!("MCJars returned an invalid response: {error}"),
                format!("MCJars 回傳無效資料：{error}"),
            )
        })
    }

    async fn cached<T, F, Fut>(&self, suffix: &str, ttl: u64, fetch: F) -> Result<T>
    where
        T: Serialize + DeserializeOwned + Clone + Send + Sync,
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<T>>,
    {
        let key = format!("ily.gfs.versionchanger:{}:{suffix}", self.cache_scope);
        if let Some(value) = self.state.cache.get(&key).await.map_err(cache_error)? {
            return Ok(value);
        }
        let value = fetch().await?;
        self.state
            .cache
            .set(&key, ttl, &value)
            .await
            .map_err(cache_error)?;
        Ok(value)
    }

    pub async fn types(&self) -> Result<TypesResponse> {
        let path = if self.settings.api_key.is_empty() {
            "/api/v1/types"
        } else {
            "/api/organization/v1/types"
        };
        let mut response: TypesResponse = self
            .cached("types", TYPES_CACHE_TTL, || async {
                self.send(self.request(reqwest::Method::GET, path)).await
            })
            .await?;
        if !response.success {
            return Err(Error::upstream(
                "MCJars types request was unsuccessful.",
                "MCJars 類型請求未成功。",
            ));
        }
        if !self.settings.allowed_types.is_empty() {
            let mut ordered = indexmap::IndexMap::new();
            for kind in &self.settings.allowed_types {
                if let Some(value) = response.types.shift_remove(kind) {
                    ordered.insert(kind.clone(), value);
                }
            }
            response.types = ordered;
        }
        Ok(response)
    }

    pub async fn versions(&self, kind: &str) -> Result<VersionsResponse> {
        self.ensure_type(kind).await?;
        let path = format!("/api/v2/builds/{kind}?fields={FIELDS}");
        let response: VersionsResponse = self
            .cached(&format!("versions:{kind}"), BUILDS_CACHE_TTL, || async {
                self.send(self.request(reqwest::Method::GET, &path)).await
            })
            .await?;
        if response.success {
            Ok(response)
        } else {
            Err(Error::upstream(
                "MCJars versions request was unsuccessful.",
                "MCJars 版本請求未成功。",
            ))
        }
    }

    pub async fn builds(&self, kind: &str, version: &str) -> Result<BuildsResponse> {
        self.ensure_type(kind).await?;
        validate_segment(version)?;
        let path = format!("/api/v2/builds/{kind}/{version}?fields={FIELDS}");
        let response: BuildsResponse = self
            .cached(
                &format!("builds:{kind}:{version}"),
                BUILDS_CACHE_TTL,
                || async { self.send(self.request(reqwest::Method::GET, &path)).await },
            )
            .await?;
        if response.success {
            Ok(response)
        } else {
            Err(Error::upstream(
                "MCJars builds request was unsuccessful.",
                "MCJars build 請求未成功。",
            ))
        }
    }

    pub async fn lookup_hash(&self, hash: &str) -> Result<LookupResponse> {
        self.lookup(serde_json::json!({"hash": {"sha256": hash}}), false)
            .await
    }

    pub async fn manifest(&self, build: u64) -> Result<LookupResponse> {
        self.lookup(serde_json::json!({"id": build}), true).await
    }

    async fn lookup(&self, body: serde_json::Value, installation: bool) -> Result<LookupResponse> {
        let fields = if installation {
            format!("{FIELDS},installation")
        } else {
            FIELDS.into()
        };
        let path = format!("/api/v2/build?fields={fields}");
        let response: LookupResponse = self
            .send(self.request(reqwest::Method::POST, &path).json(&body))
            .await?;
        if response.success || !installation {
            Ok(response)
        } else {
            Err(Error::upstream(
                "MCJars lookup was unsuccessful.",
                "MCJars 反查未成功。",
            ))
        }
    }

    async fn ensure_type(&self, kind: &str) -> Result<()> {
        validate_segment(kind)?;
        if self.types().await?.types.contains_key(kind) {
            Ok(())
        } else {
            Err(Error::forbidden(
                "type_not_allowed",
                "This software type is not enabled.",
                "此軟體類型未啟用。",
            ))
        }
    }
}

fn validate_segment(value: &str) -> Result<()> {
    if !value.is_empty()
        && value.len() <= 100
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        Ok(())
    } else {
        Err(Error::bad(
            "path",
            "Invalid software type or version.",
            "軟體類型或版本無效。",
        ))
    }
}

fn cache_error(error: anyhow::Error) -> Error {
    tracing::warn!(%error, "Version Changer cache operation failed");
    Error::new(
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        "cache",
        "Cache operation failed.",
        "快取操作失敗。",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_safe_url_segments_are_accepted() {
        assert!(validate_segment("PAPER").is_ok());
        assert!(validate_segment("1.21.4-R0.1").is_ok());
        assert!(validate_segment("../secret").is_err());
        assert!(validate_segment("a/b").is_err());
    }

    #[test]
    fn cache_windows_match_the_public_contract() {
        assert_eq!(TYPES_CACHE_TTL, 300);
        assert_eq!(BUILDS_CACHE_TTL, 120);
    }
}
