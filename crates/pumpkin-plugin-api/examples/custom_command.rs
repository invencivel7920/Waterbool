//! A plugin that registers a custom `/hello` command and replies to its sender.
//! Demonstrates building a command with the public SDK and handling its execution.
#![cfg(target_family = "wasm")]

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, TextComponent,
    command::{Command, CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    register_plugin,
};

struct HelloCommand;

impl CommandHandler for HelloCommand {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        sender.send_message(TextComponent::text("Hello from custom-command!"));
        Ok(1)
    }
}

impl Plugin for HelloCommand {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "custom-command".into(),
            version: "0.1.0".into(),
            authors: Vec::new(),
            description: "Registers a /hello command".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let names = vec!["hello".to_string()];
        let cmd = Command::new(&names, "Says hello to the player").execute(Self);
        context
            .register_command(cmd, "custom.command.hello".to_string())
            .await;
        tracing::info!("custom-command loaded");
        Ok(())
    }
}

register_plugin!(HelloCommand);
