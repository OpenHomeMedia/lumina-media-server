use async_trait::async_trait;

#[derive(Debug, Clone)]
pub struct MetadataResult {
    pub title: String,
    pub year: Option<i32>,
    pub item_type: String, // "movie" or "tv"
    pub plot: Option<String>,
    pub poster_url: Option<String>,
}

#[async_trait]
pub trait MetadataProvider: Send + Sync {
    /// Search for a media item by query
    async fn search(&self, query: &str) -> anyhow::Result<Vec<MetadataResult>>;
    
    /// Get details by provider-specific ID (not implementing yet for MVP but defining interface)
    async fn details(&self, id: &str) -> anyhow::Result<MetadataResult>;
}

pub mod nfo;
pub mod tmdb;
