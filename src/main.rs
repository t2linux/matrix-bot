use anyhow::Result;
use dotenv::dotenv;
use matrix_sdk::{
    config::SyncSettings,
    room::Room,
    ruma::{events::room::message::OriginalSyncRoomMessageEvent, events::room::message::RoomMessageEventContent, events::room::message::MessageType},
    Client,
};
use std::env;
use std::sync::Arc;
use crate::links::LinkStore;

mod links;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    dotenv().ok();

    // Load LinkStore
    let link_store = Arc::new(LinkStore::new("links.json").await?);

    let homeserver_url = env::var("MATRIX_HOMESERVER").expect("MATRIX_HOMESERVER not set");
    let username = env::var("MATRIX_USERNAME").expect("MATRIX_USERNAME not set");
    let password = env::var("MATRIX_PASSWORD").expect("MATRIX_PASSWORD not set");

    let homeserver_url = if !homeserver_url.starts_with("http") {
        format!("https://{}", homeserver_url)
    } else {
        homeserver_url
    };

    let client = Client::builder()
        .homeserver_url(homeserver_url)
        .build()
        .await?;

    client.matrix_auth().login_username(&username, &password).await?;

    // Share link_store with event handler
    let store_clone = link_store.clone();
    
    client.add_event_handler(move |event: OriginalSyncRoomMessageEvent, room: Room| {
        let store = store_clone.clone();
        async move {
            let RoomMessageEventContent { msgtype, .. } = event.content;

            if let MessageType::Text(text_content) = msgtype {
                let body = text_content.body;
                if body.starts_with(".wiki ") {
                    let argument = body.trim_start_matches(".wiki ").trim();
                    if let Some(link) = store.get(argument) {
                        let response = format!("Link for {}: {}", argument, link);
                        // Send response
                        let content = RoomMessageEventContent::text_plain(response);
                        if let Err(e) = room.send(content).await {
                             eprintln!("Failed to send message: {}", e);
                        }
                    } else {
                         // Optional: reply not found, or just ignore
                         let response = format!("No wiki link found for '{}'", argument);
                         let content = RoomMessageEventContent::text_plain(response);
                         if let Err(e) = room.send(content).await {
                             eprintln!("Failed to send message: {}", e);
                        }
                    }
                }
            }
        }
    });

    println!("Bot started!");
    client.sync(SyncSettings::default()).await?;

    Ok(())
}
