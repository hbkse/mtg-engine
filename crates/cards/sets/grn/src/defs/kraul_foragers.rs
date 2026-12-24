use crate::helpers::*;
use crate::ids::KRAUL_FORAGERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Kraul Foragers: Undergrowth — When this creature enters, you gain 1 life for each creature card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAUL_FORAGERS,
        "Kraul Foragers",
        "{4}{G}",
        &["Insect", "Scout"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: PlayerRef::Controller,
            amount: undergrowth(),
        })
        .with_text("Undergrowth — When this creature enters, you gain 1 life for each creature card in your graveyard."),
    )
}
