use mongodb::{
    bson::doc,
    options::ClientOptions,
    Client,
};

pub async fn connect() -> Result<Client, Box<dyn std::error::Error>> {
    let uri = std::env::var("MONGO_URI")
        .map_err(|_| "You must set the MONGO_URI environment variable")?;

    let mut options = ClientOptions::parse(&uri).await?;
    options.app_name = Some("axum-server".to_string());

    let client = Client::with_options(options)?;
    Ok(client)
}

pub async fn verify_connection(client: &Client) -> mongodb::error::Result<()> {
    client
        .database("rust") // Use the "rust" database for the ping command
        .run_command(doc! { "ping": 1 }, None)
        .await?;
    Ok(())
}
