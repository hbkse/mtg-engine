use crate::helpers::*;
use crate::ids::EMERGENCY_PHYTOMEDIC_SEED_SUTURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Emergency Phytomedic: This creature enters prepared.
// // Seed Suture: Put a +1/+1 counter on target creature. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMERGENCY_PHYTOMEDIC_SEED_SUTURE,
        "Emergency Phytomedic",
        "{G/W}",
        &["Dryad", "Cleric"],
        1,
        1,
    )
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(seed_suture(EMERGENCY_PHYTOMEDIC_SEED_SUTURE))
}
