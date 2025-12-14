use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Index for library_id
        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_media_items_library_id")
                    .table(MediaItems::Table)
                    .col(MediaItems::LibraryId)
                    .to_owned(),
            )
            .await?;

        // Index for title
        manager
            .create_index(
                Index::create()
                    .if_not_exists()
                    .name("idx_media_items_title")
                    .table(MediaItems::Table)
                    .col(MediaItems::Title)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_index(
                Index::drop()
                    .name("idx_media_items_title")
                    .table(MediaItems::Table)
                    .to_owned(),
            )
            .await?;

        manager
            .drop_index(
                Index::drop()
                    .name("idx_media_items_library_id")
                    .table(MediaItems::Table)
                    .to_owned(),
            )
            .await?;

        Ok(())
    }
}

#[derive(DeriveIden)]
enum MediaItems {
    Table,
    LibraryId,
    Title,
}
