use crate::{PACKAGE_NAME, mcjars::McJars, models::TypesView, settings::Settings};
use axum::extract::Query;
use serde::{Deserialize, Serialize};
use shared::{
    GetState, State,
    models::{
        ByUuid, admin_activity::GetAdminActivityLogger, nest_egg::NestEgg,
        user::GetPermissionManager,
    },
    response::{ApiResponse, ApiResponseResult},
};
use sqlx::Row;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

#[derive(Serialize, ToSchema)]
struct SettingsView {
    #[serde(flatten)]
    settings: Settings,
    api_key_configured: bool,
}

#[derive(Deserialize, ToSchema)]
struct SettingsInput {
    enabled_egg_uuids: Vec<uuid::Uuid>,
    allowed_types: Vec<String>,
    language: String,
    api_base_url: String,
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    clear_api_key: bool,
}

fn view(settings: Settings) -> SettingsView {
    let api_key_configured = !settings.api_key.is_empty();
    SettingsView {
        settings,
        api_key_configured,
    }
}

#[utoipa::path(get, path="/settings", responses((status=OK, body=SettingsView)))]
async fn get_settings(state: GetState, permissions: GetPermissionManager) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    let settings = state
        .settings
        .get()
        .await?
        .get_extension_settings::<Settings>(PACKAGE_NAME)?
        .clone();
    ApiResponse::new_serialized(view(settings)).ok()
}

#[utoipa::path(put, path="/settings", request_body=SettingsInput, responses((status=OK, body=SettingsView)))]
async fn put_settings(
    state: GetState,
    permissions: GetPermissionManager,
    logger: GetAdminActivityLogger,
    axum::Json(input): axum::Json<SettingsInput>,
) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    let language = if input.language == "en" {
        "en"
    } else {
        "zh-TW"
    };
    for uuid in &input.enabled_egg_uuids {
        if NestEgg::by_uuid_optional(&state.database, *uuid)
            .await?
            .is_none()
        {
            return crate::error::Error::bad(
                "egg",
                "A selected Egg no longer exists.",
                "選擇的 Egg 已不存在。",
            )
            .response(language)
            .ok();
        }
    }

    let mut application = state.settings.get_mut().await?;
    let previous = application.get_extension_settings::<Settings>(PACKAGE_NAME)?;
    let key = if input.clear_api_key {
        String::new()
    } else {
        input
            .api_key
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| previous.api_key.clone())
    };
    let mut settings = Settings {
        enabled_egg_uuids: input.enabled_egg_uuids,
        allowed_types: input.allowed_types,
        language: input.language,
        api_base_url: input.api_base_url,
        api_key: key,
    };
    if let Err(error) = settings.validate() {
        return error.response(language).ok();
    }
    *application.get_mut_extension_settings::<Settings>(PACKAGE_NAME)? = settings.clone();
    application.save().await?;
    logger
        .log(
            "settings:extensions.update",
            serde_json::json!({
                "extension": PACKAGE_NAME,
                "enabled_egg_count": settings.enabled_egg_uuids.len(),
                "allowed_types": settings.allowed_types,
                "api_key_configured": !settings.api_key.is_empty(),
            }),
        )
        .await;
    ApiResponse::new_serialized(view(settings)).ok()
}

#[derive(Deserialize, ToSchema)]
struct EggsQuery {
    #[serde(default)]
    search: String,
    #[serde(default = "one")]
    page: i64,
}
fn one() -> i64 {
    1
}

#[derive(Serialize, ToSchema)]
struct EggView {
    uuid: uuid::Uuid,
    label: String,
}
#[derive(Serialize, ToSchema)]
struct EggsView {
    items: Vec<EggView>,
    total: i64,
    page: i64,
}

#[utoipa::path(get, path="/eggs", responses((status=OK, body=EggsView)))]
async fn eggs(
    state: GetState,
    permissions: GetPermissionManager,
    Query(query): Query<EggsQuery>,
) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    let page = query.page.clamp(1, 10_000);
    let search = query.search.chars().take(256).collect::<String>();
    let rows = sqlx::query(
        "SELECT nest_eggs.uuid, nests.name || ' / ' || nest_eggs.name AS label, COUNT(*) OVER() AS total \
         FROM nest_eggs JOIN nests ON nests.uuid=nest_eggs.nest_uuid \
         WHERE nest_eggs.name ILIKE '%' || $1 || '%' OR nests.name ILIKE '%' || $1 || '%' \
         ORDER BY nests.name, nest_eggs.name LIMIT 100 OFFSET $2",
    )
    .bind(search)
    .bind((page - 1) * 100)
    .fetch_all(state.database.read())
    .await?;
    let total = rows
        .first()
        .map(|row| row.try_get("total"))
        .transpose()?
        .unwrap_or(0);
    let items = rows
        .into_iter()
        .map(|row| {
            Ok(EggView {
                uuid: row.try_get("uuid")?,
                label: row.try_get("label")?,
            })
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()?;
    ApiResponse::new_serialized(EggsView { items, total, page }).ok()
}

#[utoipa::path(get, path="/types", responses((status=OK, body=TypesView)))]
async fn types(state: GetState, permissions: GetPermissionManager) -> ApiResponseResult {
    permissions.has_admin_permission("extensions.manage")?;
    let settings = state
        .settings
        .get()
        .await?
        .get_extension_settings::<Settings>(PACKAGE_NAME)?
        .clone();
    let result = match McJars::new(state.0.clone(), settings.clone()) {
        Ok(client) => client.types().await,
        Err(error) => Err(error),
    };
    match result {
        Ok(result) => ApiResponse::new_serialized(TypesView {
            language: settings.language,
            types: result.types,
        })
        .ok(),
        Err(error) => error.response(&settings.language).ok(),
    }
}

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .routes(routes!(get_settings, put_settings))
        .routes(routes!(eggs))
        .routes(routes!(types))
        .with_state(state.clone())
}
