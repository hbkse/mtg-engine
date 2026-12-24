use crate::ids::LABORATORY_BRUTE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Laboratory Brute: When this creature enters, mill four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LABORATORY_BRUTE,
        "Laboratory Brute",
        "{3}{U}",
        &["Zombie", "Horror"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(4),
        })
        .with_text("When this creature enters, mill four cards."),
    )
}
