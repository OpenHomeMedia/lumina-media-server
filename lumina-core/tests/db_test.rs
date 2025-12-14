use lumina_core::db;

#[tokio::test]
async fn test_db_connection_and_migration() {
    let database_url = "sqlite::memory:"; // Use in-memory DB for test
    let result = db::establish_connection(database_url).await;
    
    assert!(result.is_ok());
    let _conn = result.unwrap();
    // If we reached here, migrations ran successfully on in-memory DB
}
