use mongodb::{Client, Database};
use crate::config::Config;

pub async fn connect_db(config: &Config) -> Result<Database, mongodb::error::Error> {
    let client = Client::with_uri_str(&config.database_url).await?;

    client
        .database("admin")
        .run_command(mongodb::bson::doc! {"ping": 1}, None)
        .await?;

    println!("✅ Successfully connected to MongoDB");

    Ok(client.database("portfolio"))
}

pub async fn init_collections(db: &Database) -> Result<(), mongodb::error::Error> {
    let collections = db.list_collection_names(None).await?;

    if !collections.iter().any(|name| name == "contacts") {
        db.create_collection("contacts", None).await?;
        println!("✅ Created 'contacts' collection");
    }

    if !collections.iter().any(|name| name == "projects") {
        db.create_collection("projects", None).await?;
        println!("✅ Created 'projects' collection");
    }

    Ok(())
}