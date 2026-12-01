use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SoftwareType {
    pub name: String,
    pub icon: String,
    pub homepage: String,
    pub description: String,
    pub experimental: bool,
    pub deprecated: bool,
    pub builds: u64,
    pub versions: SoftwareVersionCounts,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(default)]
pub struct SoftwareVersionCounts {
    pub minecraft: u64,
    pub project: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default, PartialEq)]
#[serde(
    rename_all(serialize = "snake_case", deserialize = "camelCase"),
    default
)]
pub struct Build {
    pub id: u64,
    #[serde(rename(serialize = "kind", deserialize = "type"), alias = "kind")]
    pub kind: String,
    #[serde(alias = "project_version_id")]
    pub project_version_id: Option<String>,
    #[serde(alias = "version_id")]
    pub version_id: Option<String>,
    #[serde(alias = "build_number")]
    pub build_number: u64,
    pub experimental: bool,
    pub created: Option<String>,
    pub installation: Vec<Vec<InstallationStep>>,
}

impl Build {
    pub fn display_version(&self) -> String {
        self.version_id
            .clone()
            .or_else(|| self.project_version_id.clone())
            .unwrap_or_else(|| "unknown".into())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct VersionInfo {
    pub id: String,
    pub java: Option<u16>,
    pub supported: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(
    rename_all(serialize = "snake_case", deserialize = "camelCase"),
    default
)]
pub struct VersionSummary {
    #[serde(rename(serialize = "kind", deserialize = "type"), alias = "kind")]
    pub kind: Option<String>,
    pub supported: Option<bool>,
    pub java: Option<u16>,
    pub builds: u64,
    pub latest: Build,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum InstallationStep {
    Download {
        url: String,
        file: String,
        #[serde(default)]
        size: Option<u64>,
    },
    Unzip {
        location: String,
        file: String,
    },
    Remove {
        location: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(default)]
pub struct TypesResponse {
    pub success: bool,
    pub types: IndexMap<String, SoftwareType>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(default)]
pub struct VersionsResponse {
    pub success: bool,
    pub builds: IndexMap<String, VersionSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(default)]
pub struct BuildsResponse {
    pub success: bool,
    pub builds: Vec<Build>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LookupResponse {
    pub success: bool,
    pub build: Option<Build>,
    pub latest: Option<Build>,
    pub version: Option<VersionInfo>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct InstalledResponse {
    pub build: Option<Build>,
    pub latest: Option<Build>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TypesView {
    pub language: String,
    pub types: IndexMap<String, SoftwareType>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct InstallResult {
    pub build: Build,
    pub jarfile_updated: bool,
    pub image_updated: bool,
    pub image: Option<String>,
    pub warnings: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_current_mcjars_camel_case_schema() {
        let json = r#"{
          "success": true,
          "build": {"id":12,"type":"PAPER","versionId":"1.21.4","buildNumber":42,
            "experimental":false,"installation":[[{"type":"download","url":"https://x.test/server.jar","file":"server.jar","size":10}]]},
          "latest":{"id":13,"type":"PAPER","versionId":"1.21.4","buildNumber":43},
          "version":{"id":"1.21.4","java":21,"supported":true}
        }"#;
        let data: LookupResponse = serde_json::from_str(json).unwrap();
        assert!(data.success);
        assert_eq!(data.build.unwrap().build_number, 42);
        assert_eq!(data.version.unwrap().java, Some(21));
    }

    #[test]
    fn serializes_builds_with_the_calagopus_snake_case_contract() {
        let build: Build = serde_json::from_value(serde_json::json!({
            "id": 12,
            "type": "PAPER",
            "projectVersionId": null,
            "versionId": "1.21.4",
            "buildNumber": 42,
            "experimental": false
        }))
        .unwrap();
        let response = InstalledResponse {
            build: Some(build.clone()),
            latest: Some(Build {
                id: 13,
                build_number: 43,
                ..build
            }),
        };
        let json = serde_json::to_value(response).unwrap();
        assert_eq!(json["build"]["kind"], "PAPER");
        assert_eq!(json["build"]["build_number"], 42);
        assert_eq!(json["latest"]["build_number"], 43);
        assert!(json["build"].get("type").is_none());
        assert!(json["build"].get("buildNumber").is_none());
        let cached: Build = serde_json::from_value(json["build"].clone()).unwrap();
        assert_eq!(cached.kind, "PAPER");
        assert_eq!(cached.build_number, 42);
    }

    #[test]
    fn serializes_version_summary_kind_without_exposing_mcjars_type() {
        let summary: VersionSummary = serde_json::from_value(serde_json::json!({
            "type": "SNAPSHOT",
            "builds": 1,
            "latest": {
                "id": 7,
                "type": "VANILLA",
                "versionId": "25w37a",
                "buildNumber": 1,
                "experimental": true
            }
        }))
        .unwrap();
        let json = serde_json::to_value(summary).unwrap();
        assert_eq!(json["kind"], "SNAPSHOT");
        assert_eq!(json["latest"]["kind"], "VANILLA");
        assert!(json.get("type").is_none());
        let cached: VersionSummary = serde_json::from_value(json).unwrap();
        assert_eq!(cached.kind.as_deref(), Some("SNAPSHOT"));
        assert_eq!(cached.latest.build_number, 1);
    }

    #[test]
    fn rejects_unknown_manifest_step() {
        let json = r#"{"type":"execute","command":"rm -rf /"}"#;
        assert!(serde_json::from_str::<InstallationStep>(json).is_err());
    }
}
