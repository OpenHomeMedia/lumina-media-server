use sea_orm_migration::{prelude::*, schema::*};

use super::m20251214_002004_create_libraries_table::Libraries;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(MediaItems::Table)
                    .if_not_exists()
                    .col(pk_auto(MediaItems::Id))
                    .col(integer(MediaItems::LibraryId))
                    .col(string(MediaItems::Title))
                    .col(integer(MediaItems::Year).null())
                    .col(string(MediaItems::Path))
                    .col(string(MediaItems::MetadataJson).null()) // JSON string or actual JSON type
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-media_items-library_id")
                            .from(MediaItems::Table, MediaItems::LibraryId)
                            .to(Libraries::Table, Libraries::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(MediaItems::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum MediaItems {
    Table,
    Id,
    LibraryId,
    Title,
    Year,
    Path,
    MetadataJson,
}
