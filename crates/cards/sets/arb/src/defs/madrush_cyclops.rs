use crate::helpers::*;
use crate::ids::MADRUSH_CYCLOPS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Madrush Cyclops: Creatures you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MADRUSH_CYCLOPS,
        "Madrush Cyclops",
        "{1}{B}{R}{G}",
        &["Cyclops", "Warrior"],
        3,
        4,
    )
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
}
