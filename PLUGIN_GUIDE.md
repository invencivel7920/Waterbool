# Guia de Plugins do Pumpkin

Este guia ensina a escrever plugins para o Pumpkin, cobrindo cada API disponível, como elas funcionam, exemplos de código, o que muda do servidor (Pumpkin) para o plugin, e o que pode ser melhorado.

---

## Índice

1. [Arquitetura e Conceitos](#arquitetura-e-conceitos)
2. [Primeiro Plugin (Hello World)](#primeiro-plugin-hello-world)
3. [O Trait `Plugin` e o Ciclo de Vida](#o-trait-plugin-e-o-ciclo-de-vida)
4. [Contexto e Registro de APIs](#contexto-e-registro-de-apis)
5. [Eventos (~80 tipos)](#eventos)
6. [Comandos](#comandos)
7. [Scheduler (Tarefas Atrasadas e Repetidas)](#scheduler)
8. [IA de Mobs (AiGoal)](#ia-de-mobs-aigoal)
9. [Persistent Data (NBT Customizado)](#persistent-data)
10. [Itens (ItemStack)](#itens-itemstack)
11. [Blocos (Block/BlockState)](#blocos)
12. [Datapacks](#datapacks)
13. [Geração de Mundo (Worldgen)](#geracao-de-mundo-worldgen)
14. [Receitas e Encantamentos](#receitas-e-encantamentos)
15. [Mobs (Wrappers Tipados)](#mobs-wrappers-tipados)
16. [Inventário](#inventario)
17. [IPC entre Plugins](#ipc-entre-plugins)
18. [Forms, Display, GUI, Keys, Registry, Logging, Permissions, Team, Gametest](#outras-apis)
19. [O que Muda do Pumpkin para o Plugin](#o-que-muda-do-pumpkin-para-o-plugin)
20. [O que Pode Melhorar e Como](#o-que-pode-melhorar-e-como)
21. [Referência Rápida de Todas as APIs](#referencia-rapida-de-todas-as-apis)

---

## Arquitetura e Conceitos

O Pumpkin tem uma camada de plugins separada do servidor principal, com quatro camadas:

| Camada | Crate | Função |
|--------|-------|--------|
| **WIT (Interface)** | `pumpkin-plugin-wit` | Contrato ABI versão 0.2.1 (~50 interfaces .wit) |
| **SDK (Guest Rust)** | `pumpkin-plugin-api` | Bindings gerados + traits + macro `register_plugin!` |
| **Host Wasm** | `pumpkin-plugin-host` / `pumpkin-wasm-host` | Runtime Wasmtime que carrega componentes `.wasm` |
| **Host Nativo** | `pumpkin-plugin-host` | Carrega `.so`/`.dll`/`.dylib` nativos |

O plugin roda como um **guest** (Wasm ou nativo) dentro do servidor. O servidor (host) chama exports do plugin (`on_load`, `handle_event`, etc.) e o plugin chama imports do host via o `Context`.

**Diferença fundamental do servidor:** No servidor você tem acesso direto a todos os tipos e funções internas. No plugin você acessa apenas o que o WIT expõe, através do `Context` e dos tipos do SDK (`Server`, `Entity`, `ItemStack`, etc.).

---

## Primeiro Plugin (Hello World)

### Cargo.toml

```toml
[package]
name = "meu-plugin"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
pumpkin-plugin-api = { path = "../crates/pumpkin-plugin-api" }

[target.'cfg(target_family = "wasm")'.dependencies]
# Nenhuma dependência extra necessária para Wasm
```

### Código (src/lib.rs)

```rust
//! Meu primeiro plugin do Pumpkin
#![cfg(target_family = "wasm")]

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, register_plugin, Result, Server,
    text::TextComponent,
    logging::Logger,
};

struct MeuPlugin;

impl Plugin for MeuPlugin {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "meu-plugin".into(),
            version: "0.1.0".into(),
            authors: vec!["Seu Nome".into()],
            description: "Plugin de exemplo".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let logger = context.logger();
        logger.info("Meu plugin carregou com sucesso!");
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> {
        Ok(())
    }
}

register_plugin!(MeuPlugin);
```

### Compilação

Para Wasm (recomendado):

```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
```

O arquivo `.wasm` resultante vai em `target/wasm32-unknown-unknown/release/meu_plugin.wasm`.

Para colocar no servidor, copie o `.wasm` para o diretório de plugins do servidor Pumpkin e reinicie.

---

## O Trait `Plugin` e o Ciclo de Vida

Localizado em `crates/pumpkin-plugin-api/src/lib.rs`.

```rust
pub trait Plugin: Send + Sync + 'static {
    fn new() -> Self;
    fn metadata(&self) -> PluginMetadata;
    async fn on_load(&self, context: Context) -> Result<()>;
    async fn on_unload(&self, context: Context) -> Result<()>;
    async fn handle_ipc_message(
        &self,
        sender: PluginId,
        message: IpcMessage,
    ) -> Result<()>;
}
```

| Método | Quando é chamado | O que fazer |
|--------|------------------|-------------|
| `new()` | Uma vez, na carga do plugin | Inicializar estado interno do plugin |
| `metadata()` | Durante o registro | Retornar nome, versão, autor, descrição, dependências, permissões |
| `on_load(context)` | Após o registro, async | Registrar eventos, comandos, tasks, IA, geradores de chunk, encantamentos, receitas, etc. |
| `on_unload(context)` | Quando o plugin é descarregado | Limpar recursos, cancelar tasks, remover handlers |
| `handle_ipc_message(sender, message)` | Quando outro plugin envia IPC | Processar mensagem recebida de outro plugin |

**Importante:** `on_load` recebe o `Context`, que é a porta de entrada para tudo o mais. Não guarde o `Context` para depois se ele não for `Send`/`Sync` — use-o apenas dentro de `on_load` ou clone os handlers que precisam.

---

## Contexto e Registro de APIs

O `Context` é o ponto de entrada para registrar tudo:

```rust
pub struct Context {
    // métodos para registrar handlers
}
```

Principais métodos de registro (via `Context`):

- `register_event_handler<EK: EventKind>(handler, blocking)` → `u32` (handler_id)
- `register_command_handler<H: CommandHandler>(handler)` → `u32`
- `register_command_suggestion<H: CommandSuggestionHandler>(handler)` → `u32`
- `register_ai_goal<G: AiGoal>(goal)` → `u32`
- `schedule_delayed_task(delay_ticks, handler)` → `u32`
- `schedule_repeating_task(period_ticks, handler)` → `u32`
- `cancel_task(task_id)` → `bool`

---

## Eventos (~80 tipos)

Arquivo: `crates/pumpkin-plugin-api/src/events.rs`

### Como funciona

O servidor dispara um evento → o host chama `handle-event(id, server, event)` → o dispatcher faz lookup no `handler_id` registrado via `Context::register_event_handler` → seu `EventHandler` recebe um `EventRef` (referência emprestada do host) para ler ou editar o evento.

O evento é um **recurso emprestado do host**, não um valor que se move. Ele permanece válido durante todo o callback, incluindo awaits, e o host o recupera quando o handler retorna.

### Blocking vs Notification

- **Blocking:** Pode chamar `EventRef::set()` para modificar o evento. Handlers posteriores veem a modificação.
- **Notification:** `set()` retorna `EventAccessError`. Útil quando você só quer observar, não modificar.

### Exemplo: Cancelar chat de jogador

```rust
use pumpkin_plugin_api::{
    Context, EventHandler, Plugin, PluginMetadata, register_plugin, Result,
    events::{EventKind, PlayerChatEvent, EventAccessError},
};

struct ChatPlugin;

impl Plugin for ChatPlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "chat-filter".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Filtra palavrões no chat".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_event_handler::<PlayerChatEvent>(
            Box::new(|server, event_ref| {
                Box::pin(async move {
                    // Ler o evento
                    match PlayerChatEvent::get(event_ref) {
                        Ok(chat_event) => {
                            let message = &chat_event.message;
                            if message.contains("palavrao") {
                                // Bloquear a mensagem (cancelar o evento)
                                // Como não há campo cancel direto, podemos editar a mensagem
                                let edited = PlayerChatEvent {
                                    message: "[mensagem filtrada]".into(),
                                    ..chat_event
                                };
                                let _ = edited.set(event_ref);
                            }
                        }
                        Err(EventAccessError) => {
                            // Evento de tipo diferente, ignorar
                        }
                    }
                    Ok(())
                })
            }),
            true, // blocking = pode editar
        ).await;
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> { Ok(()) }
}

register_plugin!(ChatPlugin);
```

### Principais tipos de evento

Os tipos de evento estão em `crates/pumpkin-plugin-api/src/events/kinds.rs` e incluem:

- `PlayerJoinEvent`, `PlayerLeaveEvent`
- `PlayerChatEvent`
- `PlayerMoveEvent`
- `PlayerInteractEvent`
- `BlockBreakEvent`, `BlockPlaceEvent`, `BlockGrowEvent`
- `EntityDamageEvent`, `EntityDeathEvent`, `EntitySpawnEvent`
- `InventoryClickEvent`, `InventoryCraftEvent`, `FurnaceEvent`, `BrewEvent`
- `ChunkLoadEvent`, `ChunkSaveEvent`
- `ServerTickEvent`

Cada tipo implementa `EventKind` com `EVENT_TYPE`, `get()` e `set()`.

---

## Comandos

Arquivo: `crates/pumpkin-plugin-api/src/commands.rs`

### Como funciona

Você registra um `CommandHandler` (executa o comando) e opcionalmente um `CommandSuggestionHandler` (autocompletar argumentos). O host chama `handle_command` ou `handle_command_suggestion` quando o jogador digita o comando.

### Exemplo: Comando `/meucomando`

```rust
use pumpkin_plugin_api::{
    Context, CommandHandler, CommandSuggestionHandler, Plugin, PluginMetadata,
    register_plugin, Result, Server, text::TextComponent,
    commands::{CommandError, CommandSuggestionRequest},
};

struct MeuComando;

impl CommandHandler for MeuComando {
    async fn handle(
        &self,
        sender: pumpkin_plugin_api::CommandSender,
        server: Server,
        args: Vec<String>,
    ) -> Result<(), CommandError> {
        if args.is_empty() {
            return Err(CommandError::CommandFailed("Uso: /meucomando <nome>".into()));
        }
        let nome = &args[0];
        server.broadcast_message(TextComponent::text(format!("Olá, {}!", nome)));
        Ok(())
    }
}

impl Plugin for MeuPlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "meu-comando".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Comando de exemplo".into(),
            dependencies: Vec::new(),
            permissions: vec!["meuplugin.comando".into()],
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_command_handler("meucomando", Box::new(MeuComando)).await;
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> { Ok(()) }
}

register_plugin!(MeuPlugin);
```

> Nota: O registro exato de comandos depende da versão da WIT. Verifique `Context::register_command_handler` na sua versão do SDK.

---

## Scheduler (Tarefas Atrasadas e Repetidas)

Arquivo: `crates/pumpkin-plugin-api/src/scheduler.rs`

### Como funciona

Você registra uma closure que recebe `Server` e retorna um futuro. O servidor executa a closure após um atraso (ticks) ou periodicamente (a cada N ticks). Retorna um `task_id` que pode ser usado para cancelar.

```rust
pub fn schedule_delayed_task<F, Fut>(delay_ticks: u64, handler: F) -> u32
where F: FnOnce(Server) -> Fut + Send + 'static,
      Fut: Future<Output = ()> + Send + 'static;

pub fn schedule_repeating_task<F, Fut>(period_ticks: u64, handler: F) -> u32
where F: Fn(Server) -> Fut + Send + Sync + 'static,
      Fut: Future<Output = ()> + Send + 'static;
```

### Exemplo: Tarefa repetida (a cada 20 ticks = 1 segundo)

```rust
use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, register_plugin, Result, Server};
use pumpkin_plugin_api::scheduler;

struct SchedulerPlugin;

impl Plugin for SchedulerPlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "scheduler-demo".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Demo de scheduler".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let task_id = context.schedule_repeating_task(20, move |server| {
            Box::pin(async move {
                server.broadcast_message(pumpkin_plugin_api::text::TextComponent::text("Tick do scheduler!"));
            })
        });
        tracing::info!("Task registrada com id {}", task_id);
        Ok(())
    }

    async fn on_unload(&self, context: Context) -> Result<()> {
        // cancelar tasks se necessário
        Ok(())
    }
}

register_plugin!(SchedulerPlugin);
```

---

## IA de Mobs (AiGoal)

Arquivo: `crates/pumpkin-plugin-api/src/ai.rs`

### Como funciona

Você implementa o trait `AiGoal` com 5 callbacks async: `can_start`, `should_continue`, `start`, `tick`, `stop`. Registra com `Context::register_ai_goal`. O servidor chama esses callbacks no tick da entidade.

```rust
pub trait AiGoal: Send + Sync + 'static {
    async fn can_start(&self, server: Server, entity: Entity) -> bool { false }
    async fn should_continue(&self, server: Server, entity: Entity) -> bool { true }
    async fn start(&self, server: Server, entity: Entity) {}
    async fn tick(&self, server: Server, entity: Entity) {}
    async fn stop(&self, server: Server, entity: Entity) {}
}
```

### Exemplo: IA de mob que olha para o jogador mais próximo

```rust
use pumpkin_plugin_api::{
    Context, AiGoal, Plugin, PluginMetadata, register_plugin, Result,
    Server, Entity,
};

struct SeguirJogador;

impl AiGoal for SeguirJogador {
    async fn can_start(&self, _server: Server, _entity: Entity) -> bool {
        true // sempre pode startar
    }

    async fn tick(&self, server: Server, entity: Entity) {
        // Aqui você usaria a API de mundo para mover a entidade
        // toward o jogador mais próximo
        tracing::info!("Seguindo jogador...");
    }
}

impl Plugin for SeguirJogadorPlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "ai-demo".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Demo de IA".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_ai_goal(SeguirJogador);
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> { Ok(()) }
}

register_plugin!(SeguirJogadorPlugin);
```

---

## Persistent Data (NBT Customizado)

Arquivo: `crates/pumpkin-plugin-api/src/persistent_data.rs`

### Como funciona

Analogous to Bukkit's `PersistentDataHolder`. Permite armazenar dados NBT customizados em `ItemStack`, `Entity`, `BlockEntity`, `Chunk`, `World`, `Player`.

```rust
pub trait PersistentDataHolder {
    async fn set_custom_data(&self, namespace: &str, key: &str, value: &NbtTree);
    async fn get_custom_data(&self, namespace: &str, key: &str) -> Option<NbtTree>;
    async fn remove_custom_data(&self, namespace: &str, key: &str);
}
```

### Exemplo: Armazenar nível de habilidade em um item

```rust
use pumpkin_plugin_api::{
    Context, PersistentDataHolder, Plugin, PluginMetadata, register_plugin, Result,
    ItemStack, persistent_data::{string_tree, int_tree},
};

struct ItemDataPlugin;

impl Plugin for ItemDataPlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "item-data".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Demo de persistent data".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        // Exemplo: criar um item com dados customizados
        let mut item = ItemStack::of("minecraft:stone", 1);
        item.set_custom_data("meuplugin", "nivel", &int_tree(5)).await;
        item.set_custom_data("meuplugin", "dono", &string_tree("Jogador1")).await;

        // Ler de volta
        if let Some(nivel) = item.get_custom_data("meuplugin", "nivel").await {
            tracing::info!("Nível armazenado: {:?}", nivel);
        }

        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> { Ok(()) }
}

register_plugin!(ItemDataPlugin);
```

Helpers de NBT disponíveis: `string_tree`, `int_tree`, `long_tree`, `short_tree`, `byte_tree`, `bool_tree`, `float_tree`, `double_tree`, `byte_array_tree`, `int_array_tree`, `long_array_tree`.

---

## Itens (ItemStack)

Arquivo: `crates/pumpkin-plugin-api/src/item.rs`

### Como funciona

`ItemStack` representa uma pilha de itens. Você pode criar, verificar tipo, quantidade, encantamentos, data components, NBT customizado.

### Exemplo

```rust
use pumpkin_plugin_api::{
    ItemStack, ItemStackExt, Context, Plugin, PluginMetadata, register_plugin, Result,
};

struct ItemPlugin;

impl Plugin for ItemPlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "item-demo".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Demo de itens".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, _context: Context) -> Result<()> {
        let item = ItemStack::of("minecraft:diamond", 64);
        tracing::info!("Item: {}, quantidade: {}", item.type_id(), item.amount());
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> { Ok(()) }
}

register_plugin!(ItemPlugin);
```

---

## Blocos (Block/BlockState)

Arquivo: `crates/pumpkin-plugin-api/src/block.rs`

### Como funciona

`Block` e `BlockState` permitem ler e escrever blocos em chunks via `ChunkBuffer`. Você pode obter o tipo do bloco, estados, e modificar blocos no mundo.

### Exemplo

```rust
use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, register_plugin, Result,
    block::{Block, BlockState},
    world::ChunkBuffer,
};

struct BlockPlugin;

impl Plugin for BlockPlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "block-demo".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Demo de blocos".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, _context: Context) -> Result<()> {
        // Exemplo: verificar tipo de bloco
        // let block = chunk_buffer.get_block(x, y, z);
        // if block.state_id() == "minecraft:stone" { ... }
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> { Ok(()) }
}

register_plugin!(BlockPlugin);
```

---

## Datapacks

Arquivo: `crates/pumpkin-plugin-api/src/datapack.rs`

### Como funciona

O `DatapackManager` (obtido via `server.get_datapack_manager()`) permite listar, ativar, desativar e recarregar datapacks, e executar funções/tags.

### Exemplo

```rust
use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, register_plugin, Result, Server,
    datapack::EnablePosition,
};

struct DatapackPlugin;

impl Plugin for DatapackPlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "datapack-demo".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Demo de datapacks".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, _context: Context) -> Result<()> {
        // Exemplo: listar datapacks
        // let manager = server.get_datapack_manager();
        // for pack in manager.list_all_packs() {
        //     tracing::info!("{} enabled={}", pack.name, pack.is_enabled);
        // }
        // manager.enable_pack("meu_pack".into(), EnablePosition::Last).await?;
        // manager.reload().await?;
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> { Ok(()) }
}

register_plugin!(DatapackPlugin);
```

---

## Geração de Mundo (Worldgen)

Arquivo: `crates/pumpkin-plugin-api/src/worldgen.rs`

### Como funciona

Você implementa um `ChunkGenerator` que gera chunks por fases: biomas, noise, surface, features. Registra com o contexto.

### Exemplo

```rust
use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, register_plugin, Result,
    worldgen::ChunkGenerator,
};

struct MeuGerador;

impl ChunkGenerator for MeuGerador {
    // Implementar fases de geração
}

impl Plugin for WorldgenPlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "worldgen-demo".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Demo de worldgen".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        // Registrar gerador
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> { Ok(()) }
}

register_plugin!(WorldgenPlugin);
```

---

## Receitas e Encantamentos

### Receitas (shaped, shapeless, cozimento)

Arquivo: `crates/pumpkin-plugin-api/src/recipe.rs`

```rust
use pumpkin_plugin_api::{
    recipe::ShapedRecipeBuilder, ItemStack, Context, Plugin, PluginMetadata,
    register_plugin, Result,
};

struct RecipePlugin;

impl Plugin for RecipePlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "recipe-demo".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Demo de receitas".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        ShapedRecipeBuilder::new("meuplugin:diamond_block", ItemStack::of("minecraft:diamond_block", 1))
            .pattern(["DD", "DD"])
            .key('D', "minecraft:diamond")
            .register_to_context(&context)
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> { Ok(()) }
}

register_plugin!(RecipePlugin);
```

### Encantamentos

Arquivo: `crates/pumpkin-plugin-api/src/enchantment.rs`

```rust
use pumpkin_plugin_api::{
    enchantment::EnchantmentBuilder, text::TextComponent, Context, Plugin,
    PluginMetadata, register_plugin, Result,
};

struct EnchantmentPlugin;

impl Plugin for EnchantmentPlugin {
    fn new() -> Self { Self }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "enchantment-demo".into(),
            version: "0.1.0".into(),
            authors: vec![],
            description: "Demo de encantamentos".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        EnchantmentBuilder::new("meuplugin:fogo", TextComponent::text("Fogo"))
            .max_level(3)
            .register_to_context(&context)
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> { Ok(()) }
}

register_plugin!(EnchantmentPlugin);
```

---

## Mobs (Wrappers Tipados)

Arquivo: `crates/pumpkin-plugin-api/src/mobs.rs`

O SDK fornece wrappers tipados para mobs existentes: `Sheep`, `Wolf`, `Cat`, `Villager`, `Creeper`, `Slime`, `Enderman`, `IronGolem`, `Fox`, `Shulker`, `Zombie`, `Ageable`.

Cada wrapper tem getters/setters específicos (cor da ovelha, dono do lobo, profissão do aldeão, fuse do creeper, etc.).

Exemplo de uso com `.cast::<T>()` para downcasting.

---

## Inventário

Arquivo: `crates/pumpkin-plugin-api/src/inventory.rs`

Permite abrir inventários, ler/escrever slots, interagir com containers.

---

## IPC entre Plugins

O método `handle_ipc_message` no trait `Plugin` permite que plugins se comuniquem enviando mensagens binárias (`IpcMessage = list<u8>`) identificados por `PluginId` (string).

---

## Outras APIs

| API | Arquivo | O que faz |
|-----|---------|-----------|
| `forms` | `forms.rs` | Formulários Bedrock (modal, dropdown, etc.) |
| `display` | `display.rs` | Entidades de exibição (text, block, interaction) |
| `gui` | `pumpkin-core/src/plugin/api/gui.rs` | GUI/screens (chats, telas) |
| `keys` | `keys.rs` | Chaves de registro (blocos, itens, entidades) |
| `registry` | `registry.rs` | Registro de tipos e handlers |
| `logging` | `logging.rs` | Log do plugin (info, warn, error) |
| `permissions` | `permissions.rs` | Verificação de permissões de jogadores |
| `team` | `team.rs` | Times/scoreboard teams |
| `gametest` | `gametest.rs` | Framework de testes de jogo |
| `inventory` | `inventory.rs` | Inventários e slots |

---

## O que Muda do Pumpkin para o Plugin

| Aspecto | Servidor (Pumpkin) | Plugin (Guest) |
|---------|-------------------|----------------|
| Acesso a tipos | Todos os tipos internos (`pumpkin-core::*`) | Apenas tipos expostos pelo WIT/SDK |
| Memória | Heap normal do servidor | Wasm linear memory (isolada) |
| Concorrência | Tokio + Rayon, sincronizado no tick | Callbacks async, host gerencia o tick |
| Estado global | Acesso direto a `Server`, `Level`, etc. | Através de `Context` e `Server` emprestado |
| Eventos | Chamada direta de funções internas | Via `handle-event` export do host |
| Blocos/Itens/Mobs | Registro direto no `registry.rs` | Leitura/escrita de existentes (não é possível registrar novos tipos via WIT atual) |
| Compilação | `cargo build` (nativo) | `cargo build --target wasm32-unknown-unknown` |
| Distribuição | Binário do servidor | Arquivo `.wasm` ou `.so`/`.dll` |

---

## O que Pode Melhorar e Como

### 1. Registro de Novos Blocos, Itens e Mobs via WIT

**Problema:** O WIT atual só permite ler/escrever blocos, itens e mobs existentes do vanilla. Não há como registrar um bloco, item ou mob totalmente novo sem modificar o servidor.

**Solução:** Estender o WIT com interfaces `register_block`, `register_item`, `register_entity_type` e implementar no host. O plugin passaria definições (texturas, modelos, comportamentos) e o servidor as adicionaria aos registros.

### 2. Exemplos de Plugins no Repositório

**Problema:** Não há exemplos práticos de plugins no repositório.

**Solução:** Adicionar um diretório `crates/pumpkin-plugin-api/examples/` com plugins completos para cada categoria (chat filter, comando, IA, persistent data, worldgen, etc.).

### 3. Documentação de Plugin

**Problema:** Não há guia de escrita de plugins no repositório (aponta para `pumpkin-plugin-api`, que não tem guia).

**Solução:** Criar este guia (`PLUGIN_GUIDE.md`) e mantê-lo atualizado, além de adicionar doc comments detalhados em cada módulo do SDK.

### 4. Tipagem Mais Forte para Eventos

**Problema:** Alguns eventos usam `Result<T, String>` em vez de tipos de erro específicos.

**Solução:** Definir tipos de erro dedicados por categoria de evento (ex.: `EventAccessError` já existe, mas poderia ser mais granular).

### 5. Suporte a Bedrock Forms no SDK

**Problema:** A API de `forms` existe no WIT mas pode ter pouca documentação/exemplos.

**Solução:** Adicionar builders type-safe para forms Bedrock no SDK.

### 6. Shutdown Gracioso de Plugins

**Problema:** `on_unload` é chamado mas o host ignora o resultado ("The host ignores the result at every call site, so an error here is dropped").

**Solução:** Logar erros de `on_unload` no host para debug, ou permitir que plugins vetem o unload em casos específicos.

### 7. Cache de Componentes Wasm

**Problema:** O cache de componentes Wasm existe (`cache.rs`) mas pode não invalidar corretamente quando o plugin muda.

**Solução:** Adicionar hash do arquivo `.wasm` ao nome do cache para forçar re-carregamento em atualizações.

---

## Referência Rápida de Todas as APIs

### Módulo raiz (`lib.rs`)
- `Plugin` trait: `new()`, `metadata()`, `on_load(context)`, `on_unload(context)`, `handle_ipc_message(sender, message)`
- `PluginMetadata { name, version, authors, description, dependencies, permissions }`
- `Context`: ponto de entrada para todos os registros
- `Result<T, E = String>`: tipo de resultado dos callbacks
- `register_plugin!(Tipo)`: macro para exportar o plugin

### Eventos (`events.rs`)
- `EventHandler<EK: EventKind>` trait
- `Context::register_event_handler::<EK>(handler, blocking)`
- `EventRef::get()` / `EventRef::set()`
- `EventKind { EVENT_TYPE, get(), set() }`
- Tipos: `PlayerChatEvent`, `PlayerJoinEvent`, `BlockBreakEvent`, `EntityDamageEvent`, etc.

### Comandos (`commands.rs`)
- `CommandHandler` trait: `handle(sender, server, args)`
- `CommandSuggestionHandler` trait: `suggest(sender, server, request)`
- `CommandError::CommandFailed(msg)`

### Scheduler (`scheduler.rs`)
- `Context::schedule_delayed_task(delay_ticks, handler)` → `u32`
- `Context::schedule_repeating_task(period_ticks, handler)` → `u32`
- `Context::cancel_task(task_id)` → `bool`

### IA (`ai.rs`)
- `AiGoal` trait: `can_start`, `should_continue`, `start`, `tick`, `stop`
- `Context::register_ai_goal(goal)` → `u32`

### Persistent Data (`persistent_data.rs`)
- `PersistentDataHolder` trait: `set_custom_data`, `get_custom_data`, `remove_custom_data`
- NBT helpers: `string_tree`, `int_tree`, `long_tree`, `short_tree`, `byte_tree`, `bool_tree`, `float_tree`, `double_tree`, `byte_array_tree`, `int_array_tree`, `long_array_tree`

### Itens (`item.rs`)
- `ItemStack::of(type_id, amount)`
- `ItemStackExt` para operações estendidas

### Blocos (`block.rs`)
- `Block`, `BlockState`
- `ChunkBuffer::get_block(x, y, z)` / `set_block(x, y, z, block)`

### Datapacks (`datapack.rs`)
- `Server::get_datapack_manager()` → `DatapackManager`
- `list_all_packs()`, `enable_pack(name, position)`, `reload()`
- `EnablePosition::First`, `EnablePosition::Last`

### Worldgen (`worldgen.rs`)
- `ChunkGenerator` trait com fases de geração

### Receitas (`recipe.rs`)
- `ShapedRecipeBuilder`, `ShapelessRecipeBuilder`
- `.register_to_context(&context).await`

### Encantamentos (`enchantment.rs`)
- `EnchantmentBuilder::new(key, display_name)`
- `.max_level(n)`, `.register_to_context(&context).await`

### Mobs (`mobs.rs`)
- Wrappers: `Sheep`, `Wolf`, `Cat`, `Villager`, `Creeper`, `Slime`, `Enderman`, `IronGolem`, `Fox`, `Shulker`, `Zombie`, `Ageable`
- `.cast::<T>()` para downcasting

### Outras
- `forms.rs`: Formulários Bedrock
- `display.rs`: Entidades de exibição
- `inventory.rs`: Inventários
- `logging.rs`: Log do plugin
- `permissions.rs`: Verificação de permissões
- `team.rs`: Times
- `gametest.rs`: Testes de jogo
- `ipc`: Mensagens entre plugins

---

**Nota:** Este guia foi escrito com base na WIT v0.2.1 e no SDK `pumpkin-plugin-api` da versão 0.3.1+26.4.1-26.70 do Pumpkin. Algumas assinaturas podem mudar entre versões — sempre verifique o código-fonte do SDK na sua versão.