use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("webhook_calls", |table| {
        table.id();
        table.string("name");
        table.text("url");
        table.json("headers");
        table.json("payload");
        table.json("attachments").nullable();
        table.json("exception").nullable();
        table.string("created_at").index();
        table.string("updated_at");
    }).await
}
