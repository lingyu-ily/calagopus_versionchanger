use crate::{
    error::{Error, Result},
    mcjars::McJars,
    models::{InstallResult, InstallationStep, InstalledResponse, LookupResponse},
    settings::Settings,
};
use axum::http::StatusCode;
use shared::{
    State,
    models::{
        UpdatableModel,
        server::{Server, UpdateServerOptions},
        server_variable::ServerVariable,
    },
};
use std::path::{Component, Path};

pub struct Context {
    pub state: State,
    pub server: Server,
    pub settings: Settings,
}

impl Context {
    pub fn enabled(&self) -> Result<()> {
        if self.settings.enabled(self.server.egg.uuid) {
            Ok(())
        } else {
            Err(Error::forbidden(
                "egg_disabled",
                "Version Changer is not enabled for this server Egg.",
                "此伺服器的 Egg 尚未啟用版本切換器。",
            ))
        }
    }

    async fn wings(&self) -> Result<wings_api::client::WingsClient> {
        self.server
            .node
            .fetch_cached(&self.state.database)
            .await
            .map_err(database_error)?
            .api_client(&self.state.database)
            .await
            .map(|client| {
                client.ignoring(
                    self.server
                        .subuser_ignored_files
                        .clone()
                        .unwrap_or_default(),
                )
            })
            .map_err(|error| wings_error("connect", error))
    }

    async fn require_offline(&self, client: &wings_api::client::WingsClient) -> Result<()> {
        let response = client
            .get_servers_server_utilization(self.server.uuid)
            .await
            .map_err(|error| wings_error("utilization", error))?;
        if is_offline(response.utilization.state) {
            Ok(())
        } else {
            Err(Error::new(
                StatusCode::CONFLICT,
                "server_online",
                "The server must be fully offline before changing versions.",
                "切換版本前，伺服器必須完全離線。",
            ))
        }
    }

    pub async fn installed(&self) -> Result<InstalledResponse> {
        self.enabled()?;
        let client = self.wings().await?;
        let version = client
            .get_servers_server_version(
                self.server.uuid,
                &wings_api::servers_server_version::get::Query {
                    game: Some(wings_api::Game::MinecraftJava),
                    ..Default::default()
                },
            )
            .await;
        let hash = match version {
            Ok(response) if !response.hash.is_empty() => response.hash.to_string(),
            Ok(_) => {
                return Ok(InstalledResponse {
                    build: None,
                    latest: None,
                });
            }
            Err(wings_api::client::ApiHttpError::Http(StatusCode::NOT_FOUND, _)) => {
                return Ok(InstalledResponse {
                    build: None,
                    latest: None,
                });
            }
            Err(error) => return Err(wings_error("hash", error)),
        };
        let found = McJars::new(self.state.clone(), self.settings.clone())?
            .lookup_hash(&hash)
            .await?;
        Ok(InstalledResponse {
            build: found.build,
            latest: found.latest,
        })
    }

    pub async fn install(&self, build_id: u64, delete_files: bool) -> Result<InstallResult> {
        self.enabled()?;
        let _lock = self
            .state
            .cache
            .lock(
                format!("ily.gfs.versionchanger:install:{}", self.server.uuid),
                Some(900),
                Some(1),
            )
            .await
            .map_err(|_| {
                Error::new(
                    StatusCode::CONFLICT,
                    "install_busy",
                    "Another version installation is already running for this server.",
                    "此伺服器已有另一個版本安裝工作正在執行。",
                )
            })?;

        if delete_files
            && self
                .server
                .subuser_ignored_files
                .as_ref()
                .is_some_and(|files| !files.is_empty())
        {
            return Err(Error::forbidden(
                "wipe_scope",
                "Wipe install is unavailable when the account has hidden server paths.",
                "帳號有隱藏的伺服器路徑時，不能使用清空安裝。",
            ));
        }

        let client = self.wings().await?;
        self.require_offline(&client).await?;
        let lookup = McJars::new(self.state.clone(), self.settings.clone())?
            .manifest(build_id)
            .await?;
        let build = validate_manifest(&lookup, build_id)?;
        let allowed = McJars::new(self.state.clone(), self.settings.clone())?
            .types()
            .await?
            .types
            .contains_key(&build.kind);
        if !allowed {
            return Err(Error::forbidden(
                "type_not_allowed",
                "The selected build belongs to a disabled software type.",
                "所選 build 屬於未啟用的軟體類型。",
            ));
        }

        let mut mutated = false;
        let mut operation_index = 0usize;
        if delete_files {
            operation_index += 1;
            let entries = self
                .root_entries(&client)
                .await
                .map_err(|error| partial_if(error, mutated, operation_index))?;
            if !entries.is_empty() {
                for chunk in entries.chunks(500) {
                    self.require_offline(&client)
                        .await
                        .map_err(|error| partial_if(error, mutated, operation_index))?;
                    client
                        .post_servers_server_files_delete(
                            self.server.uuid,
                            &wings_api::servers_server_files_delete::post::RequestBody {
                                root: "/".into(),
                                files: chunk.iter().cloned().map(Into::into).collect(),
                            },
                        )
                        .await
                        .map_err(|error| {
                            partial_if(wings_error("wipe", error), mutated, operation_index)
                        })?;
                    mutated = true;
                }
            }
        } else {
            operation_index += 1;
            self.require_offline(&client).await?;
            match client
                .post_servers_server_files_delete(
                    self.server.uuid,
                    &wings_api::servers_server_files_delete::post::RequestBody {
                        root: "/".into(),
                        files: vec!["libraries".into()],
                    },
                )
                .await
            {
                Ok(_) | Err(wings_api::client::ApiHttpError::Http(StatusCode::NOT_FOUND, _)) => {
                    mutated = true;
                }
                Err(error) => {
                    return Err(partial_if(
                        wings_error("remove_libraries", error),
                        mutated,
                        operation_index,
                    ));
                }
            }
        }

        for group in &build.installation {
            for step in group {
                operation_index += 1;
                self.require_offline(&client)
                    .await
                    .map_err(|error| partial_if(error, mutated, operation_index))?;
                execute_step(&client, self.server.uuid, step)
                    .await
                    .map_err(|error| partial_if(error, true, operation_index))?;
                mutated = true;
            }
        }

        let mut warnings = Vec::new();
        let jarfile_updated = match self.update_jarfile().await {
            Ok(true) => true,
            Ok(false) => {
                warnings.push(message(
                    &self.settings.language,
                    "The server.jar file was installed, but this Egg has no SERVER_JARFILE variable.",
                    "已安裝 server.jar，但此 Egg 沒有 SERVER_JARFILE 變數。",
                ));
                false
            }
            Err(error) => {
                tracing::warn!(%error, "could not update SERVER_JARFILE");
                warnings.push(message(
                    &self.settings.language,
                    "The server.jar file was installed, but SERVER_JARFILE could not be updated.",
                    "已安裝 server.jar，但無法更新 SERVER_JARFILE。",
                ));
                false
            }
        };

        let required_java = lookup
            .version
            .and_then(|version| version.java)
            .unwrap_or(21);
        let selected_image = select_java_image(&self.server.egg.docker_images, required_java);
        let image_updated = if let Some(image) = &selected_image {
            self.update_image(image).await.unwrap_or_else(|error| {
                tracing::warn!(%error, "could not update server Java image");
                warnings.push(message(
                    &self.settings.language,
                    "The server files were installed, but the Java Docker image could not be updated.",
                    "伺服器檔案已安裝，但無法更新 Java Docker image。",
                ));
                false
            })
        } else {
            warnings.push(message(
                &self.settings.language,
                &format!("No Docker image matching Java {required_java} is available in this Egg."),
                &format!("此 Egg 沒有符合 Java {required_java} 的 Docker image。"),
            ));
            false
        };

        Ok(InstallResult {
            build,
            jarfile_updated,
            image_updated,
            image: selected_image,
            warnings,
        })
    }

    async fn root_entries(&self, client: &wings_api::client::WingsClient) -> Result<Vec<String>> {
        let mut names = Vec::new();
        let mut page = 1;
        loop {
            let response = client
                .get_servers_server_files_list(
                    self.server.uuid,
                    &wings_api::servers_server_files_list::get::Query {
                        directory: Some("/".into()),
                        ignored: self.server.subuser_ignored_files.clone(),
                        per_page: Some(1000),
                        page: Some(page),
                        ..Default::default()
                    },
                )
                .await
                .map_err(|error| wings_error("list", error))?;
            names.extend(
                response
                    .entries
                    .into_iter()
                    .map(|entry| entry.name.to_string()),
            );
            if names.len() as u64 >= response.total {
                break;
            }
            if names.len() > 10_000 {
                return Err(Error::bad(
                    "wipe_limit",
                    "The server root contains too many entries to wipe safely.",
                    "伺服器根目錄項目過多，無法安全清空。",
                ));
            }
            page += 1;
        }
        Ok(names)
    }

    async fn update_jarfile(&self) -> anyhow::Result<bool> {
        let variables = ServerVariable::all_by_server_uuid_egg_uuid(
            &self.state.database,
            self.server.uuid,
            self.server.egg.uuid,
        )
        .await?;
        let Some(variable) = variables
            .iter()
            .find(|value| value.variable.env_variable == "SERVER_JARFILE")
        else {
            return Ok(false);
        };
        ServerVariable::create(
            &self.state.database,
            self.server.uuid,
            variable.variable.uuid,
            "server.jar",
        )
        .await?;
        self.server.clone().batch_sync(&self.state).await;
        Ok(true)
    }

    async fn update_image(&self, image: &str) -> anyhow::Result<bool> {
        if self.server.image == image {
            return Ok(false);
        }
        let mut server = self.server.clone();
        server
            .update(
                &self.state,
                UpdateServerOptions {
                    image: Some(image.into()),
                    ..Default::default()
                },
            )
            .await?;
        server.batch_sync(&self.state).await;
        Ok(true)
    }
}

fn validate_manifest(lookup: &LookupResponse, requested_id: u64) -> Result<crate::models::Build> {
    let build = lookup.build.clone().ok_or_else(|| {
        Error::upstream(
            "MCJars did not return the selected build.",
            "MCJars 未回傳所選 build。",
        )
    })?;
    if build.id != requested_id || build.kind.is_empty() || build.installation.is_empty() {
        return Err(Error::upstream(
            "MCJars returned an incomplete or mismatched installation manifest.",
            "MCJars 回傳的安裝 manifest 不完整或與選擇不符。",
        ));
    }
    for group in &build.installation {
        if group.is_empty() {
            return Err(Error::upstream(
                "MCJars returned an empty installation group.",
                "MCJars 回傳空白的安裝步驟群組。",
            ));
        }
        for step in group {
            validate_step(step)?;
        }
    }
    Ok(build)
}

fn validate_step(step: &InstallationStep) -> Result<()> {
    match step {
        InstallationStep::Download { url, file, .. } => {
            let parsed = url::Url::parse(url).map_err(|_| invalid_manifest())?;
            if !matches!(parsed.scheme(), "http" | "https")
                || parsed.host_str().is_none()
                || !parsed.username().is_empty()
                || parsed.password().is_some()
                || !safe_path(file)
            {
                return Err(invalid_manifest());
            }
        }
        InstallationStep::Unzip { location, file } => {
            if !(location == "." || safe_path(location)) || !safe_path(file) {
                return Err(invalid_manifest());
            }
        }
        InstallationStep::Remove { location } => {
            if !safe_path(location) {
                return Err(invalid_manifest());
            }
        }
    }
    Ok(())
}

fn invalid_manifest() -> Error {
    Error::upstream(
        "MCJars returned an unsafe installation manifest.",
        "MCJars 回傳不安全的安裝 manifest。",
    )
}

fn safe_path(value: &str) -> bool {
    if value.is_empty() || value.len() > 1024 || Path::new(value).is_absolute() {
        return false;
    }
    let mut has_normal_component = false;
    for part in Path::new(value).components() {
        match part {
            Component::Normal(_) => has_normal_component = true,
            Component::CurDir => {}
            _ => return false,
        }
    }
    has_normal_component
}

async fn execute_step(
    client: &wings_api::client::WingsClient,
    server: uuid::Uuid,
    step: &InstallationStep,
) -> Result<()> {
    match step {
        InstallationStep::Download { url, file, .. } => {
            client
                .post_servers_server_files_pull(
                    server,
                    &wings_api::servers_server_files_pull::post::RequestBody {
                        root: "/".into(),
                        url: url.as_str().into(),
                        file_name: Some(file.as_str().into()),
                        use_header: false,
                        foreground: true,
                    },
                )
                .await
                .map_err(|error| wings_error("download", error))?;
        }
        InstallationStep::Unzip { location, file } => {
            client
                .post_servers_server_files_decompress(
                    server,
                    &wings_api::servers_server_files_decompress::post::RequestBody {
                        root: if location == "." {
                            "/".into()
                        } else {
                            location.as_str().into()
                        },
                        file: file.as_str().into(),
                        foreground: true,
                    },
                )
                .await
                .map_err(|error| wings_error("unzip", error))?;
        }
        InstallationStep::Remove { location } => {
            client
                .post_servers_server_files_delete(
                    server,
                    &wings_api::servers_server_files_delete::post::RequestBody {
                        root: "/".into(),
                        files: vec![location.as_str().into()],
                    },
                )
                .await
                .map_err(|error| wings_error("remove", error))?;
        }
    }
    Ok(())
}

pub fn select_java_image(
    images: &indexmap::IndexMap<compact_str::CompactString, compact_str::CompactString>,
    java: u16,
) -> Option<String> {
    let re = regex::Regex::new(r"(?i)(?:java|jdk)[^0-9]{0,4}([0-9]{1,2})(?:[^0-9]|$)").unwrap();
    images.iter().find_map(|(label, image)| {
        [label.as_str(), image.as_str()]
            .iter()
            .any(|candidate| {
                re.captures_iter(candidate).any(|capture| {
                    capture.get(1).and_then(|v| v.as_str().parse::<u16>().ok()) == Some(java)
                })
            })
            .then(|| image.to_string())
    })
}

fn partial_if(error: Error, mutated: bool, step: usize) -> Error {
    if mutated { error.partial(step) } else { error }
}

fn is_offline(state: wings_api::ServerState) -> bool {
    matches!(state, wings_api::ServerState::Offline)
}

fn wings_error(action: &'static str, error: impl std::fmt::Debug) -> Error {
    let details = format!("{error:?}");
    tracing::error!(?error, action, "Version Changer Wings operation failed");
    Error::new(
        StatusCode::BAD_GATEWAY,
        "wings",
        format!("Wings failed during {action}: {details}"),
        format!("Wings 在 {action} 步驟失敗：{details}"),
    )
}

fn database_error(error: impl std::fmt::Display) -> Error {
    tracing::error!(%error, "Version Changer database operation failed");
    Error::new(
        StatusCode::INTERNAL_SERVER_ERROR,
        "database",
        "Database operation failed.",
        "資料庫操作失敗。",
    )
}

fn message(language: &str, en: &str, zh: &str) -> String {
    if language == "en" { en } else { zh }.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indexmap::IndexMap;

    #[test]
    fn manifest_validation_checks_identity_and_paths() {
        let mut lookup = LookupResponse {
            success: true,
            build: Some(crate::models::Build {
                id: 7,
                kind: "PAPER".into(),
                installation: vec![vec![InstallationStep::Download {
                    url: "https://example.test/server.jar".into(),
                    file: "server.jar".into(),
                    size: None,
                }]],
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(validate_manifest(&lookup, 7).is_ok());
        lookup.build.as_mut().unwrap().installation[0][0] = InstallationStep::Remove {
            location: "../outside".into(),
        };
        assert!(validate_manifest(&lookup, 7).is_err());
        lookup.build.as_mut().unwrap().installation[0][0] = InstallationStep::Remove {
            location: ".".into(),
        };
        assert!(validate_manifest(&lookup, 7).is_err());
        assert!(validate_manifest(&lookup, 8).is_err());
    }

    #[test]
    fn manifest_download_rejects_embedded_credentials() {
        let step = InstallationStep::Download {
            url: "https://user:pass@example.test/server.jar".into(),
            file: "server.jar".into(),
            size: None,
        };
        assert!(validate_step(&step).is_err());
    }

    #[test]
    fn image_matching_is_exact_and_preserves_egg_order() {
        let images = IndexMap::from([
            ("Java 17".into(), "ghcr.io/ptero/yolks:java_17".into()),
            ("Java 21".into(), "ghcr.io/ptero/yolks:java_21".into()),
        ]);
        assert_eq!(
            select_java_image(&images, 21).as_deref(),
            Some("ghcr.io/ptero/yolks:java_21")
        );
        assert!(select_java_image(&images, 1).is_none());

        let unrelated_number = IndexMap::from([(
            "Default".into(),
            "registry17.example.test/minecraft:latest".into(),
        )]);
        assert!(select_java_image(&unrelated_number, 17).is_none());
    }

    #[test]
    fn only_the_offline_wings_state_allows_installation() {
        assert!(is_offline(wings_api::ServerState::Offline));
        assert!(!is_offline(wings_api::ServerState::Starting));
        assert!(!is_offline(wings_api::ServerState::Stopping));
        assert!(!is_offline(wings_api::ServerState::Running));
    }

    #[test]
    fn failures_after_mutation_are_marked_partial() {
        let error = partial_if(Error::upstream("failed", "失敗"), true, 4);
        assert!(error.may_be_partial);
        assert_eq!(error.failed_step, Some(4));
        let error = partial_if(Error::upstream("failed", "失敗"), false, 1);
        assert!(!error.may_be_partial);
        assert_eq!(error.failed_step, None);
    }
}
