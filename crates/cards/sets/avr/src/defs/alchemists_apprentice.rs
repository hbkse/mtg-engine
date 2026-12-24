use crate::ids::ALCHEMISTS_APPRENTICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Alchemist's Apprentice: Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALCHEMISTS_APPRENTICE,
        "Alchemist's Apprentice",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::draw(1))
            .with_text("Sacrifice this creature: Draw a card."),
    )
}
