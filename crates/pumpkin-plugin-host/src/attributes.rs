//! Entity attribute types and modifiers.
//!
//! This interface is type-only: it defines attribute enums and modifier records.

use pumpkin_macros::api;

pub const API_SINCE: &str = "0.1.0";

/// A Minecraft entity attribute.
#[api]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Attribute {
    AirDragModifier,
    Armor,
    ArmorToughness,
    AttackDamage,
    AttackKnockback,
    AttackSpeed,
    BelowNameDistance,
    BlockBreakSpeed,
    BlockInteractionRange,
    Bounciness,
    BurningTime,
    CameraDistance,
    ExplosionKnockbackResistance,
    EntityInteractionRange,
    FallDamageMultiplier,
    FlyingSpeed,
    FollowRange,
    FrictionModifier,
    Gravity,
    JumpStrength,
    KnockbackResistance,
    Luck,
    MaxAbsorption,
    MaxHealth,
    MiningEfficiency,
    MovementEfficiency,
    MovementSpeed,
    NameTagDistance,
    OxygenBonus,
    SafeFallDistance,
    Scale,
    SneakingSpeed,
    SpawnReinforcements,
    StepHeight,
    SubmergedMiningSpeed,
    SweepingDamageRatio,
    TemptRange,
    WaterMovementEfficiency,
    WaypointTransmitRange,
    WaypointReceiveRange,
}

/// The operation applied by an attribute modifier.
#[api]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ModifierOperation {
    Add,
    MultiplyBase,
    MultiplyTotal,
}

/// A modifier applied to an entity attribute.
#[api]
#[derive(Clone, Debug)]
pub struct AttributeModifier {
    pub id: String,
    pub amount: f64,
    pub operation: ModifierOperation,
}
