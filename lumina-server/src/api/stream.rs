use axum::{

    extract::{Path, State, Request},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Router,
};
use sea_orm::{DatabaseConnection, EntityTrait};
use lumina_core::entities::{prelude::MediaItems};
use tower_http::services::ServeFile;
use tower::ServiceExt; // for oneshot
use std::sync::Arc;

use super::AppState;


use crate::api::auth::AuthUser;

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/stream/:id/master.m3u8", get(master_playlist))
        .route("/stream/:id/direct", get(direct_play))
        .with_state(state)
}

async fn master_playlist(
    State(_state): State<Arc<AppState>>,
    Path(id): Path<i32>,
    _user: AuthUser,
) -> impl IntoResponse {
    // Placeholder logic for HLS playlist generation
    format!("#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=1280x720\n/api/v1/stream/{}/720p/index.m3u8", id)
}

async fn direct_play(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i32>,
    _user: AuthUser,
    req: Request,
) -> impl IntoResponse {

    let item = match MediaItems::find_by_id(id).one(&state.db).await {
        Ok(Some(item)) => item,
        Ok(None) => return (StatusCode::NOT_FOUND, "Media not found").into_response(),
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Database error").into_response(),
    };

    // ServeFile handles Range requests automatically
    match ServeFile::new(item.path).oneshot(req).await {
        Ok(res) => res.into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, format!("File error: {}", err)).into_response(),
    }
}
