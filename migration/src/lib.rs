pub use sea_orm_migration::prelude::*;

mod m20220101_000001_create_table;
mod m20251214_002004_create_libraries_table;
mod m20251214_002004_create_media_items_table;
mod m20251214_025858_m20251214_002005_add_indices;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_create_table::Migration),
            Box::new(m20251214_002004_create_libraries_table::Migration),
            Box::new(m20251214_002004_create_media_items_table::Migration),
            Box::new(m20251214_025858_m20251214_002005_add_indices::Migration),
        ]
    }
}
