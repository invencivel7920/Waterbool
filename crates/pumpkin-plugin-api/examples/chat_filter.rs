//! A plugin that filters chat messages, cancelling any that contain a blocked word.
//! Demonstrates registering a blocking event handler.
#![cfg(target_family = "wasm")]

use pumpkin_plugin_api::{
    Context, EventHandler, EventRef, Plugin, PluginMetadata, Result, Server,
    events::{EventPriority, PlayerChatEvent},
    register_plugin,
};

struct ChatFilter;

impl Plugin for ChatFilter {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "chat-filter".into(),
            version: "0.1.0".into(),
            authors: Vec::new(),
            description: "Cancels chat messages containing blocked words".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_event_handler::<PlayerChatEvent, _>(Self, EventPriority::Normal, true);
        tracing::info!("chat-filter loaded");
        Ok(())
    }
}

impl EventHandler<PlayerChatEvent> for ChatFilter {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(msg) = event.get() else {
            return;
        };
        if msg.message.contains("blocked") {
            let blocked = PlayerChatEvent {
                player: msg.player,
                message: "Message blocked by chat filter".to_string(),
                recipients: msg.recipients,
                signature: msg.signature,
                cancelled: true,
            };
            let _ = event.set(blocked);
        }
    }
}

register_plugin!(ChatFilter);
