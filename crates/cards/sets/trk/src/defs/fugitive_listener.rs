use crate::helpers::*;
use crate::ids::FUGITIVE_LISTENER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Fugitive Listener: When this creature enters, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUGITIVE_LISTENER,
        "Fugitive Listener",
        "{2}{B}",
        &["El-Aurian", "Scout"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(discard_for(1, PlayerRef::EachOpponent))
            .with_text("When this creature enters, each opponent discards a card."),
    )
}
