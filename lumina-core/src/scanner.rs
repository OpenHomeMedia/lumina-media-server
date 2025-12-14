use crate::entities::{media_items, prelude::MediaItems};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set, TransactionTrait,
};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct Scanner;

impl Scanner {
    /// Recursively scans a directory for video files.
    pub fn scan_directory(path: &Path) -> Vec<PathBuf> {
        let supported_extensions = ["mkv", "mp4", "avi", "mov"];

        WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter(|e| {
                e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| supported_extensions.contains(&ext.to_lowercase().as_str()))
                    .unwrap_or(false)
            })
            .map(|e| e.path().to_path_buf())
            .collect()
    }

    /// Syncs the scanned files with the database for a given library.
    pub async fn sync_library(db: &DatabaseConnection, library_id: i32, path: &str) -> anyhow::Result<()> {
        let root_path = std::path::Path::new(path).canonicalize()
            .map_err(|e| anyhow::anyhow!("Invalid library path '{}': {}", path, e))?;
        
        // Ensure it's a directory
        if !root_path.is_dir() {
             anyhow::bail!("Library path is not a directory: {:?}", root_path);
        }


        let root_path_clone = root_path.clone();
        let fs_files = tokio::task::spawn_blocking(move || {
            Self::scan_directory(&root_path_clone)
        }).await.map_err(|e| anyhow::anyhow!("Scanner task failed: {}", e))?;


        // Fetch existing items from DB
        let db_items = MediaItems::find()
            .filter(media_items::Column::LibraryId.eq(library_id))
            .all(db)
            .await?;

        // Determine what to add and what to remove
        let db_paths: Vec<String> = db_items.iter().map(|item| item.path.clone()).collect();
        let fs_paths: Vec<String> = fs_files
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect();

        let to_add: Vec<&String> = fs_paths
            .iter()
            .filter(|p| !db_paths.contains(p))
            .collect();

        let to_remove: Vec<i32> = db_items
            .iter()
            .filter(|item| !fs_paths.contains(&item.path))
            .map(|item| item.id)
            .collect();

        // Transaction for atomicity
        let txn = db.begin().await?;

        // Insert new items
        for path_str in to_add {
            let path_buf = PathBuf::from(path_str);
            let file_name = path_buf
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            let new_item = media_items::ActiveModel {
                library_id: Set(library_id),
                title: Set(file_name),
                year: Set(0), // Placeholder, logic to extract year needed
                path: Set(path_str.clone()),
                metadata_json: Set("{}".to_string()),
                ..Default::default()
            };
            new_item.insert(&txn).await?;
        }

        // Remove missing items
        if !to_remove.is_empty() {
            MediaItems::delete_many()
                .filter(media_items::Column::Id.is_in(to_remove))
                .exec(&txn)
                .await?;
        }

        txn.commit().await?;

        Ok(())
    }

    /// Starts watching a directory for changes.
    pub async fn start_watcher(
        library_path: String,
        tx: std::sync::mpsc::Sender<()>,
    ) -> anyhow::Result<()> {
        use notify::{Config, RecommendedWatcher, RecursiveMode, Watcher};

        let (notify_tx, notify_rx) = std::sync::mpsc::channel();
        let mut watcher = RecommendedWatcher::new(notify_tx, Config::default())?;
        
        watcher.watch(Path::new(&library_path), RecursiveMode::Recursive)?;

        for res in notify_rx {
            match res {
                Ok(_event) => {
                    // Simple debounce could happen here or in receiver
                    let _ = tx.send(()); 
                }
                Err(e) => eprintln!("watch error: {:?}", e),
            }
        }
        Ok(())
    }
}

