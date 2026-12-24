use crate::helpers::*;
use crate::ids::HINTERLAND_SANCTIFIER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hinterland Sanctifier: Whenever another creature you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HINTERLAND_SANCTIFIER,
        "Hinterland Sanctifier",
        "{W}",
        &["Rabbit", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::gain_life(1))
            .with_text("Whenever another creature you control enters, you gain 1 life."),
    )
}
