use super::{MetadataProvider, MetadataResult};
use async_trait::async_trait;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")] // Handle <movie>, <title> etc
struct MovieNfo {
    title: String,
    year: Option<i32>,
    plot: Option<String>,
    #[serde(default)] // Optional in NFO
    poster: Option<String>,
}

pub struct NfoProvider;

#[async_trait]
impl MetadataProvider for NfoProvider {
    async fn search(&self, query: &str) -> anyhow::Result<Vec<MetadataResult>> {
        // NFO provider behaves differently; "query" here is actually reading file content
        // But to fit the trait, if query implies path, we parse it.
        // For now, let's assume query *is* the NFO content for simplicity
        // In real app, we'd have a different method to read from file path.
        
        let nfo: MovieNfo = quick_xml::de::from_str(query)?;
        
        Ok(vec![MetadataResult {
            title: nfo.title,
            year: nfo.year,
            item_type: "movie".to_string(),
            plot: nfo.plot,
            poster_url: nfo.poster,
        }])
    }

    async fn details(&self, _id: &str) -> anyhow::Result<MetadataResult> {
        anyhow::bail!("NFO provider does not support ID lookup")
    }
}
