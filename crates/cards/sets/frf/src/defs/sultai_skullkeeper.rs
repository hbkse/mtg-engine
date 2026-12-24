use crate::ids::SULTAI_SKULLKEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sultai Skullkeeper: When this creature enters, mill two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SULTAI_SKULLKEEPER,
        "Sultai Skullkeeper",
        "{1}{U}",
        &["Snake", "Shaman"],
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
