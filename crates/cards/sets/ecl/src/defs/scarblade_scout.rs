use crate::ids::SCARBLADE_SCOUT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Scarblade Scout: Lifelink
// When this creature enters, mill two cards. (Put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARBLADE_SCOUT,
        "Scarblade Scout",
        "{1}{B}",
        &["Elf", "Scout"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(2),
        })
        .with_text("When this creature enters, mill two cards."),
    )
}
