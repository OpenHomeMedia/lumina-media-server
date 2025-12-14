use clap::Parser;
use lumina_core::{db, scanner::Scanner};
use std::env;
use sea_orm::ActiveModelTrait;

pub mod api;


#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to scan manually
    #[arg(short, long)]
    scan: Option<String>,

    /// Library ID to sync against (default 1 for now)
    #[arg(long, default_value_t = 1)]
    library_id: i32,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    let args = Args::parse();
    
    // Connect to DB (using file-based SQLite for persistence)
    let db_url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://lumina.db?mode=rwc".to_string());
    let conn = db::establish_connection(&db_url).await?;
    
    // Ensure default library exists
    use sea_orm::EntityTrait;
    use lumina_core::entities::{libraries, prelude::Libraries};
    use sea_orm::ActiveModelTrait;
    use sea_orm::Set;
    
    if Libraries::find_by_id(args.library_id).one(&conn).await?.is_none() {
        println!("Creating default library with ID {}", args.library_id);
        let lib = libraries::ActiveModel {
            id: Set(args.library_id),
            name: Set("Default Library".to_string()),
            path: Set("/tmp".to_string()),
            r#type: Set("movies".to_string()),
            ..Default::default()
        };
        lib.insert(&conn).await?;
    }

    // Seed Admin User
    use lumina_core::entities::{users, prelude::Users};
    if Users::find().one(&conn).await?.is_none() {
        println!("Seeding default admin user (admin / admin)...");
        let hash = lumina_core::auth::hash_password("admin").unwrap();
        let user = users::ActiveModel {
            name: Set("admin".to_string()),
            password_hash: Set(hash),
            ..Default::default()
        };
        user.insert(&conn).await?;
    }


    if let Some(path) = args.scan {
        println!("Scanning directory: {}", path);
        Scanner::sync_library(&conn, args.library_id, &path).await?;
        println!("Scan complete.");
    } else {
        use crate::api;
        use std::sync::Arc;
        use std::net::SocketAddr;

        // Security Check: Ensure JWT_SECRET is set in release mode
        if !cfg!(debug_assertions) && env::var("JWT_SECRET").is_err() {
            eprintln!("CRITICAL ERROR: JWT_SECRET must be set in release mode.");
            std::process::exit(1);
        }

        println!("Starting server on 0.0.0.0:3000...");
        
        let state = Arc::new(api::AppState { db: conn });
        let app = axum::Router::new()
            .nest("/api/v1", 
                api::stream::router(state.clone())
                .merge(api::auth::router(state.clone()))
                .nest("/media", api::media::router(state))
            )
            .fallback_service(
                tower_http::services::ServeDir::new("dist")
                    .not_found_service(tower_http::services::ServeFile::new("dist/index.html"))
            );


        let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, app).await?;
    }


    Ok(())
}

