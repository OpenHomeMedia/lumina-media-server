use axum::{
    extract::{State},
    Json,
    Router,
    routing::get,
};
use sea_orm::{EntityTrait, QueryOrder, QuerySelect};
use std::sync::Arc;
use crate::api::AppState;
use lumina_core::entities::{prelude::MediaItems, media_items};
use serde::Serialize;
use crate::api::auth::AuthUser;

#[derive(Serialize)]
pub struct MediaItemResponse {
    id: i32,
    title: String,
    year: i32,
    poster_url: Option<String>,
}

pub async fn list_recent(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
) -> Json<Vec<MediaItemResponse>> {
    let items = MediaItems::find()
        .order_by_desc(media_items::Column::Id)
        .limit(20)
        .all(&state.db)
        .await
        .unwrap_or_default();

    let response = items.into_iter().map(|item| {
        // Parse metadata_json to get poster if available, or use placeholder logic
        // For MVP, if metadata_json has poster, use it.
        let poster = if let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&item.metadata_json) {
             map.get("poster").and_then(|v| v.as_str()).map(|s| s.to_string())
        } else {
            None
        };

        MediaItemResponse {
            id: item.id,
            title: item.title,
            year: item.year,
            poster_url: poster,
        }
    }).collect();

    Json(response)
}

#[derive(Serialize)]
pub struct  MediaDetailResponse {
    id: i32,
    title: String,
    year: i32,
    poster_url: Option<String>,
    plot: Option<String>,
}

pub async fn get_media_details(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i32>,
    _user: AuthUser,
) -> Result<Json<MediaDetailResponse>, (axum::http::StatusCode, String)> {
    let item = MediaItems::find_by_id(id)
        .one(&state.db)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((axum::http::StatusCode::NOT_FOUND, "Media not found".to_string()))?;

    let (poster, plot) = if let Ok(serde_json::Value::Object(map)) = serde_json::from_str(&item.metadata_json) {
         (
             map.get("poster").and_then(|v| v.as_str()).map(|s| s.to_string()),
             map.get("plot").and_then(|v| v.as_str()).map(|s| s.to_string())
         )
    } else {
        (None, None)
    };

    Ok(Json(MediaDetailResponse {
        id: item.id,
        title: item.title,
        year: item.year,
        poster_url: poster,
        plot,
    }))
}

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/recent", get(list_recent))
        .route("/:id", get(get_media_details))
        .with_state(state)
}

