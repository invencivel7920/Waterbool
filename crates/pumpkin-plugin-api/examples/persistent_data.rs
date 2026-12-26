//! A plugin that stores persistent custom data on joining players.
//! Demonstrates the `PersistentDataHolder` API (namespaced NBT data).
#![cfg(target_family = "wasm")]

use pumpkin_plugin_api::{
    Context, EventHandler, EventRef, Plugin, PluginMetadata, Result, Server,
    events::{EventPriority, PlayerJoinEvent},
    persistent_data::{PersistentDataHolder, int_tree},
    register_plugin,
};

struct PersistentDataDemo;

impl Plugin for PersistentDataDemo {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "persistent-data".into(),
            version: "0.1.0".into(),
            authors: Vec::new(),
            description: "Stores persistent custom data on players".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_event_handler::<PlayerJoinEvent, _>(Self, EventPriority::Normal, true);
        tracing::info!("persistent-data loaded");
        Ok(())
    }
}

impl EventHandler<PlayerJoinEvent> for PersistentDataDemo {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else {
            return;
        };
        let player = join.player;

        // Mark the player as having joined, persisting a value under a namespaced key.
        player.set_custom_data("demo", "joined", &int_tree(1)).await;

        // Read it back.
        let _joined = player.get_custom_data("demo", "joined").await;
    }
}

register_plugin!(PersistentDataDemo);
