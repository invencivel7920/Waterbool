//! A plugin that gives a diamond to players when they join.
//! Demonstrates inspecting and modifying a player's inventory.
#![cfg(target_family = "wasm")]

use pumpkin_plugin_api::{
    Context, EventHandler, EventRef, ItemStack, Plugin, PluginMetadata, Result, Server,
    events::{EventPriority, PlayerJoinEvent},
    register_plugin,
};

struct InventoryDemo;

impl Plugin for InventoryDemo {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "inventory-demo".into(),
            version: "0.1.0".into(),
            authors: Vec::new(),
            description: "Gives a diamond to joining players".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_event_handler::<PlayerJoinEvent, _>(Self, EventPriority::Normal, true);
        tracing::info!("inventory-demo loaded");
        Ok(())
    }
}

impl EventHandler<PlayerJoinEvent> for InventoryDemo {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(join) = event.get() else {
            return;
        };
        let player = join.player;

        // Place a diamond in the first slot of the player's main inventory.
        let () = player
            .get_inventory()
            .as_inventory()
            .set_item(0, Some(ItemStack::new("minecraft:diamond", 1)))
            .await;
    }
}

register_plugin!(InventoryDemo);
