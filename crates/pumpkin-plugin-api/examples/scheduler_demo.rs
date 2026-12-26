//! A plugin that schedules repeating tasks to broadcast messages.
//! Demonstrates the scheduler API.
#![cfg(target_family = "wasm")]

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, TextComponent, register_plugin, scheduler,
};

struct SchedulerDemo;

impl Plugin for SchedulerDemo {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "scheduler-demo".into(),
            version: "0.1.0".into(),
            authors: Vec::new(),
            description: "Broadcasts a message every minute via a repeating task".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, _context: Context) -> Result<()> {
        let _task_id = scheduler::schedule_repeating_task(
            20 * 60, // initial delay: 1 minute
            20 * 60, // period: 1 minute
            |server| async move {
                server
                    .broadcast_message(
                        TextComponent::text("Scheduled broadcast from scheduler-demo"),
                        TextComponent::text("Server"),
                    )
                    .await;
            },
        );
        tracing::info!("scheduler-demo loaded");
        Ok(())
    }
}

register_plugin!(SchedulerDemo);
