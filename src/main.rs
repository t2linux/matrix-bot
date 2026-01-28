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

    let ignore_bridge_users = env::var("IGNORE_BRIDGE_USERS")
        .map(|v| v.to_lowercase() == "true")
        .unwrap_or(false);

    let start_time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Time went backwards")
        .as_millis() as u64;

    // Share link_store with event handler
    let store_clone = link_store.clone();
    
    client.add_event_handler(move |event: OriginalSyncRoomMessageEvent, room: Room| {
        let store = store_clone.clone();
        async move {
            let sender = event.sender.as_str();
            if ignore_bridge_users && sender.starts_with("@discord_") {
                return;
            }

            if u64::from(event.origin_server_ts.get()) < start_time {
                return;
            }

            let RoomMessageEventContent { msgtype, .. } = event.content;

            if let MessageType::Text(text_content) = msgtype {
                let body = text_content.body;
                if body == ".wiki" || body.starts_with(".wiki ") {
                    let argument = body.trim_start_matches(".wiki").trim();
                    if argument.is_empty() {
                         let response = "Use .wiki list to print all available links";
                         let content = RoomMessageEventContent::text_plain(response);
                         if let Err(e) = room.send(content).await {
                             eprintln!("Failed to send message: {}", e);
                         }
                    } else if argument == "list" {
                        let keys = store.list_keys();
                        let response = if keys.is_empty() {
                            "No wiki links available.".to_string()
                        } else {
                            format!("Available wiki links: {}", keys.join(", "))
                        };
                         let content = RoomMessageEventContent::text_plain(response);
                         if let Err(e) = room.send(content).await {
                             eprintln!("Failed to send message: {}", e);
                        }
                    } else if let Some(link) = store.get(argument) {
                        let response = format!("Link for {}: {}\n(Use .wiki list to print all available links)", argument, link);
                        // Send response
                        let content = RoomMessageEventContent::text_plain(response);
                        if let Err(e) = room.send(content).await {
                             eprintln!("Failed to send message: {}", e);
                        }
                    } else {
                         // Optional: reply not found, or just ignore
                         let response = format!("No wiki link found for '{}'\n(Use .wiki list to print all available links)", argument);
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
