use crate::ids::SCREECHING_SKAAB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Screeching Skaab: When this creature enters, mill two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREECHING_SKAAB,
        "Screeching Skaab",
        "{1}{U}",
        &["Zombie"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(2),
        })
        .with_text("When this creature enters, mill two cards."),
    )
}
