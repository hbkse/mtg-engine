use crate::ids::NECROMANCERS_ASSISTANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Necromancer's Assistant: When this creature enters, mill three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROMANCERS_ASSISTANT,
        "Necromancer's Assistant",
        "{2}{B}",
        &["Zombie"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature enters, mill three cards."),
    )
}
