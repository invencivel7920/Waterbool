//! Game rules definitions and queries.
//!
//! This interface is type-only: it defines game rule enums and value variants.

use pumpkin_macros::api;

pub const API_SINCE: &str = "0.1.0";

/// A Minecraft game rule.
#[api]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GameRule {
    AdvanceTime,
    AdvanceWeather,
    AllowEnteringNetherUsingPortals,
    BlockDrops,
    BlockExplosionDropDecay,
    CommandBlockOutput,
    CommandBlocksWork,
    DrowningDamage,
    ElytraMovementCheck,
    EnderPearlsVanishOnDeath,
    EntityDrops,
    FallDamage,
    FireDamage,
    FireSpreadRadiusAroundPlayer,
    ForgiveDeadPlayers,
    FreezeDamage,
    GlobalSoundEvents,
    ImmediateRespawn,
    KeepInventory,
    LavaSourceConversion,
    LimitedCrafting,
    LocatorBar,
    LogAdminCommands,
    MaxBlockModifications,
    MaxCommandForks,
    MaxCommandSequenceLength,
    MaxEntityCramming,
    MaxMinecartSpeed,
    MaxSnowAccumulationHeight,
    MobDrops,
    MobExplosionDropDecay,
    MobGriefing,
    NaturalHealthRegeneration,
    PlayerMovementCheck,
    PlayersNetherPortalCreativeDelay,
    PlayersNetherPortalDefaultDelay,
    PlayersSleepingPercentage,
    ProjectilesCanBreakBlocks,
    Pvp,
    Raids,
    RandomTickSpeed,
    ReducedDebugInfo,
    RespawnRadius,
    SendCommandFeedback,
    ShowAdvancementMessages,
    ShowDeathMessages,
    SpawnMobs,
    SpawnMonsters,
    SpawnPatrols,
    SpawnPhantoms,
    SpawnWanderingTraders,
    SpawnWardens,
    SpawnerBlocksWork,
    SpectatorsGenerateChunks,
    SpreadVines,
    TntExplodes,
    TntExplosionDropDecay,
    UniversalAnger,
    WaterSourceConversion,
}

/// The value of a game rule.
#[api]
#[derive(Clone, Debug)]
pub enum GameRuleValue {
    Int(i32),
    Bool(bool),
}
