use crate::ids::PHANTOM_GENERAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Phantom General: Creature tokens you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_GENERAL,
        "Phantom General",
        "{3}{W}",
        &["Spirit", "Soldier"],
        2,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature().token(true).you_control(),
        1,
        1,
    ))
}
