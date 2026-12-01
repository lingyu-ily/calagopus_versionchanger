use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use shared::extensions::settings::{
    ExtensionSettings, SettingsDeserializeExt, SettingsDeserializer, SettingsSerializeExt,
    SettingsSerializer,
};
use std::collections::HashSet;
use utoipa::ToSchema;

#[derive(Clone, Serialize, Deserialize, ToSchema)]
#[serde(default)]
pub struct Settings {
    pub enabled_egg_uuids: Vec<uuid::Uuid>,
    pub allowed_types: Vec<String>,
    pub language: String,
    pub api_base_url: String,
    #[serde(skip)]
    pub api_key: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled_egg_uuids: vec![],
            allowed_types: vec![],
            language: "zh-TW".into(),
            api_base_url: "https://versions.mcjars.app".into(),
            api_key: String::new(),
        }
    }
}

impl Settings {
    pub fn validate(&mut self) -> Result<()> {
        self.language = self.language.trim().to_string();
        self.api_base_url = self.api_base_url.trim().trim_end_matches('/').to_string();
        self.api_key = self.api_key.trim().to_string();

        let parsed = url::Url::parse(&self.api_base_url).map_err(|_| {
            Error::bad(
                "api_url",
                "API base URL must be an absolute HTTP or HTTPS URL.",
                "API 基底網址必須是完整的 HTTP 或 HTTPS 網址。",
            )
        })?;
        if !matches!(parsed.scheme(), "http" | "https")
            || parsed.host_str().is_none()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.query().is_some()
            || parsed.fragment().is_some()
        {
            return Err(Error::bad(
                "api_url",
                "API base URL must not contain credentials, a query, or a fragment.",
                "API 基底網址不可包含帳密、查詢參數或片段。",
            ));
        }
        if !["zh-TW", "en"].contains(&self.language.as_str())
            || self.enabled_egg_uuids.len() > 2000
            || self.allowed_types.len() > 100
            || self.api_key.len() > 512
            || self.api_key.chars().any(char::is_control)
        {
            return Err(Error::bad("settings", "Invalid settings.", "設定無效。"));
        }

        let normalized_types = self
            .allowed_types
            .drain(..)
            .map(|value| value.trim().to_ascii_uppercase())
            .collect::<Vec<_>>();
        if normalized_types.iter().any(|value| {
            value.is_empty()
                || value.len() > 64
                || !value
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
        }) {
            return Err(Error::bad(
                "types",
                "Software types may only contain letters, numbers, underscores, and hyphens.",
                "軟體類型只能包含英文字母、數字、底線與連字號。",
            ));
        }
        let mut seen = HashSet::new();
        self.allowed_types = normalized_types
            .into_iter()
            .filter(|value| seen.insert(value.clone()))
            .collect();
        self.enabled_egg_uuids.sort_unstable();
        self.enabled_egg_uuids.dedup();
        Ok(())
    }

    pub fn enabled(&self, egg_uuid: uuid::Uuid) -> bool {
        self.enabled_egg_uuids.contains(&egg_uuid)
    }
}

#[async_trait::async_trait]
impl SettingsSerializeExt for Settings {
    async fn serialize(
        &self,
        serializer: SettingsSerializer,
    ) -> std::result::Result<SettingsSerializer, anyhow::Error> {
        serializer
            .write_serde_setting("settings", self)?
            .write_raw_encrypted_setting("api_key", self.api_key.clone())
            .await
    }
}

pub struct Deserializer;

#[async_trait::async_trait]
impl SettingsDeserializeExt for Deserializer {
    async fn deserialize_boxed(
        &self,
        deserializer: SettingsDeserializer<'_>,
    ) -> std::result::Result<ExtensionSettings, anyhow::Error> {
        let mut settings: Settings = deserializer
            .read_raw_setting("settings")
            .map(|value| serde_json::from_str(value.as_str()))
            .transpose()?
            .unwrap_or_default();
        settings.api_key = deserializer
            .read_raw_encrypted_setting("api_key")
            .await?
            .map(|value| value.to_string())
            .unwrap_or_default();
        settings.validate().map_err(anyhow::Error::from)?;
        Ok(Box::new(settings))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_disable_every_egg_and_hide_secret() {
        let mut settings = Settings::default();
        settings.api_key = "top-secret".into();
        assert!(settings.enabled_egg_uuids.is_empty());
        assert!(
            !serde_json::to_string(&settings)
                .unwrap()
                .contains("top-secret")
        );
    }

    #[test]
    fn validation_normalizes_type_order_without_duplicates() {
        let mut settings = Settings {
            allowed_types: vec![" paper ".into(), "VANILLA".into(), "PAPER".into()],
            ..Default::default()
        };
        settings.validate().unwrap();
        assert_eq!(settings.allowed_types, ["PAPER", "VANILLA"]);
    }

    #[test]
    fn validation_rejects_unsafe_api_url() {
        let mut settings = Settings {
            api_base_url: "https://user:pass@example.test/api?key=x".into(),
            ..Default::default()
        };
        assert!(settings.validate().is_err());
    }

    #[test]
    fn validation_rejects_invalid_software_type_instead_of_dropping_it() {
        let mut settings = Settings {
            allowed_types: vec!["PAPER".into(), "../HIDDEN".into()],
            ..Default::default()
        };
        assert!(settings.validate().is_err());
    }
}
