use crate::ids::ENDLESS_COCKROACHES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Endless Cockroaches: When this creature dies, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDLESS_COCKROACHES,
        "Endless Cockroaches",
        "{1}{B}{B}",
        &["Insect"],
        1,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::ReturnToHand(Objects::This))
            .with_text("When this creature dies, return it to its owner's hand."),
    )
}
