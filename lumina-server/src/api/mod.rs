pub mod stream;
pub mod auth;
pub mod media;


use sea_orm::DatabaseConnection;

pub struct AppState {
    pub db: DatabaseConnection,
}

// pub mod metadata; // Future
