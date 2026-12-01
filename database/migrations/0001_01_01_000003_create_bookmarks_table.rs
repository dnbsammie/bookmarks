use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bookmarks", |table| {
            table.id();
            table.string("title");
            table.text("url");
            table.text("description").nullable();
            table.timestamps();
        })
        .await
}
