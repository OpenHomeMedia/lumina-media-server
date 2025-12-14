use sea_orm::{Database, DatabaseConnection, DbErr};
use migration::{Migrator, MigratorTrait};

pub async fn establish_connection(database_url: &str) -> Result<DatabaseConnection, DbErr> {
    let connection = Database::connect(database_url).await?;
    Migrator::up(&connection, None).await?;
    Ok(connection)
}
