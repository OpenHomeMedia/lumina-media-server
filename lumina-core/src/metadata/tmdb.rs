use super::{MetadataProvider, MetadataResult};
use async_trait::async_trait;
use serde::Deserialize;
use std::env;

pub struct TmdbProvider {
    api_key: String,
    client: reqwest::Client,
}

impl TmdbProvider {
    pub fn new() -> anyhow::Result<Self> {
        let api_key = env::var("TMDB_API_KEY").unwrap_or_default();
        if api_key.is_empty() {
            // warn!("TMDB_API_KEY not set");
        }
        Ok(Self { 
            api_key,
            client: reqwest::Client::new(),
        })
    }
}

#[derive(Deserialize)]
struct TmdbSearchResponse {
    results: Vec<TmdbMovieResult>,
}

#[derive(Deserialize)]
struct TmdbMovieResult {
    title: String,
    release_date: Option<String>, // "YYYY-MM-DD"
    overview: Option<String>,
    poster_path: Option<String>,
}

#[async_trait]
impl MetadataProvider for TmdbProvider {
    async fn search(&self, query: &str) -> anyhow::Result<Vec<MetadataResult>> {
        if self.api_key.is_empty() {
            return Ok(vec![]);
        }

        let url = format!(
            "https://api.themoviedb.org/3/search/movie?api_key={}&query={}",
            self.api_key, query
        );

        let resp = self.client.get(&url).send().await?;
        let search_results: TmdbSearchResponse = resp.json().await?;

        let results = search_results.results.into_iter().map(|r| {
            let year = r.release_date
                .as_ref()
                .and_then(|d| d.split('-').next())
                .and_then(|y| y.parse().ok());
            
            MetadataResult {
                title: r.title,
                year,
                item_type: "movie".to_string(),
                plot: r.overview,
                poster_url: r.poster_path.map(|p| format!("https://image.tmdb.org/t/p/w500{}", p)),
            }
        }).collect();

        Ok(results)
    }

    async fn details(&self, _id: &str) -> anyhow::Result<MetadataResult> {
        // Implement get details by ID later
        anyhow::bail!("Not implemented")
    }
}
