use indexmap::IndexMap;
use serde::Serialize;
use shared::{
    State,
    extensions::{
        Extension, ExtensionPermissionsBuilder, ExtensionRouteBuilder,
        settings::ExtensionSettingsDeserializer,
    },
    permissions::PermissionGroup,
};
use std::sync::Arc;
use utoipa::ToSchema;

pub mod error;
pub mod mcjars;
pub mod models;
mod routes;
pub mod service;
pub mod settings;

pub const PACKAGE_NAME: &str = "ily.gfs.versionchanger";

#[derive(Default)]
pub struct ExtensionStruct;

#[async_trait::async_trait]
impl Extension for ExtensionStruct {
    async fn initialize(&mut self, _state: State) {
        #[derive(Serialize, ToSchema)]
        struct VersionChangerServerFields {
            version_changer_enabled: bool,
        }

        shared::models::server::ApiServer::extend(
            |server, state| {
                Box::pin(async move {
                    let enabled = state
                        .settings
                        .get()
                        .await?
                        .get_extension_settings::<settings::Settings>(PACKAGE_NAME)?
                        .enabled(server.egg.uuid);
                    Ok(enabled)
                })
            },
            |_api_server, enabled, _state| VersionChangerServerFields {
                version_changer_enabled: enabled,
            },
        );
    }

    async fn initialize_router(
        &mut self,
        state: State,
        builder: ExtensionRouteBuilder,
    ) -> ExtensionRouteBuilder {
        builder
            .add_admin_api_router(|router| {
                router.nest(
                    "/extensions/ily.gfs.versionchanger",
                    routes::admin::router(&state),
                )
            })
            .add_client_server_api_router(|router| {
                router.nest(
                    "/extensions/ily.gfs.versionchanger",
                    routes::client::router(&state),
                )
            })
    }

    async fn initialize_permissions(
        &mut self,
        _state: State,
        builder: ExtensionPermissionsBuilder,
    ) -> ExtensionPermissionsBuilder {
        builder.add_server_permission_group(
            "version-changer",
            PermissionGroup {
                description: "Minecraft version management",
                permissions: IndexMap::from([
                    ("view", "View Minecraft versions and installed version"),
                    (
                        "install",
                        "Install a Minecraft server version while offline",
                    ),
                    ("wipe", "Delete server files before installing a version"),
                ]),
            },
        )
    }

    async fn settings_deserializer(&self, _state: State) -> ExtensionSettingsDeserializer {
        Arc::new(settings::Deserializer)
    }
}
