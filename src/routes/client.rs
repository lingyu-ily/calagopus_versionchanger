use crate::{
    PACKAGE_NAME,
    mcjars::McJars,
    models::{BuildsResponse, InstallResult, InstalledResponse, TypesView, VersionsResponse},
    service::Context,
    settings::Settings,
};
use axum::extract::Path;
use serde::{Deserialize, Serialize};
use shared::{
    GetState, State,
    models::{
        server::{GetServer, GetServerActivityLogger},
        user::GetPermissionManager,
    },
    response::{ApiResponse, ApiResponseResult},
};
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

async fn context(
    state: GetState,
    server: GetServer,
    permissions: GetPermissionManager,
) -> Result<Context, ApiResponse> {
    permissions.has_server_permission("version-changer.view")?;
    let settings = state
        .settings
        .get()
        .await?
        .get_extension_settings::<Settings>(PACKAGE_NAME)?
        .clone();
    Ok(Context {
        state: state.0,
        server: server.0,
        settings,
    })
}

fn finish<T: Serialize>(ctx: &Context, result: crate::error::Result<T>) -> ApiResponseResult {
    match result {
        Ok(value) => ApiResponse::new_serialized(value).ok(),
        Err(error) => error.response(&ctx.settings.language).ok(),
    }
}

#[utoipa::path(get, path="/installed", responses((status=OK, body=InstalledResponse)))]
async fn installed(
    state: GetState,
    server: GetServer,
    permissions: GetPermissionManager,
) -> ApiResponseResult {
    let ctx = context(state, server, permissions).await?;
    let result = ctx.installed().await;
    finish(&ctx, result)
}

#[utoipa::path(get, path="/types", responses((status=OK, body=TypesView)))]
async fn types(
    state: GetState,
    server: GetServer,
    permissions: GetPermissionManager,
) -> ApiResponseResult {
    let ctx = context(state, server, permissions).await?;
    let result = async {
        ctx.enabled()?;
        Ok(TypesView {
            language: ctx.settings.language.clone(),
            types: McJars::new(ctx.state.clone(), ctx.settings.clone())?
                .types()
                .await?
                .types,
        })
    }
    .await;
    finish(&ctx, result)
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Path)]
struct TypePath {
    server: String,
    r#type: String,
}

#[utoipa::path(get, path="/types/{type}", params(TypePath), responses((status=OK, body=VersionsResponse)))]
async fn versions(
    state: GetState,
    server: GetServer,
    permissions: GetPermissionManager,
    Path(path): Path<TypePath>,
) -> ApiResponseResult {
    let ctx = context(state, server, permissions).await?;
    let kind = path.r#type.to_ascii_uppercase();
    let _ = path.server;
    let result = async {
        ctx.enabled()?;
        McJars::new(ctx.state.clone(), ctx.settings.clone())?
            .versions(&kind)
            .await
    }
    .await;
    finish(&ctx, result)
}

#[derive(Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Path)]
struct BuildPath {
    server: String,
    r#type: String,
    version: String,
}

#[utoipa::path(get, path="/types/{type}/{version}", params(BuildPath), responses((status=OK, body=BuildsResponse)))]
async fn builds(
    state: GetState,
    server: GetServer,
    permissions: GetPermissionManager,
    Path(path): Path<BuildPath>,
) -> ApiResponseResult {
    let ctx = context(state, server, permissions).await?;
    let kind = path.r#type.to_ascii_uppercase();
    let _ = path.server;
    let result = async {
        ctx.enabled()?;
        McJars::new(ctx.state.clone(), ctx.settings.clone())?
            .builds(&kind, &path.version)
            .await
    }
    .await;
    finish(&ctx, result)
}

#[derive(Deserialize, ToSchema)]
struct InstallInput {
    build: u64,
    #[serde(default)]
    delete_files: bool,
}

#[utoipa::path(post, path="/install", request_body=InstallInput, responses((status=OK, body=InstallResult)))]
async fn install(
    state: GetState,
    server: GetServer,
    permissions: GetPermissionManager,
    logger: GetServerActivityLogger,
    axum::Json(input): axum::Json<InstallInput>,
) -> ApiResponseResult {
    authorize_install(
        |permission| permissions.has_server_permission(permission),
        input.delete_files,
    )?;
    let ctx = context(state, server, permissions).await?;
    if input.build == 0 {
        return crate::error::Error::bad("build", "Select a valid build.", "請選擇有效的 build。")
            .response(&ctx.settings.language)
            .ok();
    }
    let result = ctx.install(input.build, input.delete_files).await;
    if let Ok(output) = &result {
        logger
            .log(
                "server:version.install",
                serde_json::json!({
                    "type": output.build.kind,
                    "version": output.build.display_version(),
                    "build": output.build.build_number,
                    "delete_files": input.delete_files,
                    "warning_count": output.warnings.len(),
                }),
            )
            .await;
    }
    finish(&ctx, result)
}

fn authorize_install(
    mut check: impl FnMut(&'static str) -> Result<(), ApiResponse>,
    wipe: bool,
) -> Result<(), ApiResponse> {
    check("version-changer.install")?;
    if wipe {
        check("version-changer.wipe")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowed(grants: &[&str], wipe: bool) -> bool {
        authorize_install(
            |permission| {
                if grants.contains(&permission) {
                    Ok(())
                } else {
                    Err(ApiResponse::error("forbidden"))
                }
            },
            wipe,
        )
        .is_ok()
    }

    #[test]
    fn install_and_wipe_permissions_are_independent() {
        assert!(!allowed(&[], false));
        assert!(allowed(&["version-changer.install"], false));
        assert!(!allowed(&["version-changer.install"], true));
        assert!(allowed(
            &["version-changer.install", "version-changer.wipe"],
            true
        ));
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(installed))
        .routes(routes!(types))
        .routes(routes!(versions))
        .routes(routes!(builds))
        .routes(routes!(install))
        .layer(axum::extract::DefaultBodyLimit::max(64 * 1024))
        .with_state(state.clone())
}
