use crate::ids::STONY_VOICED_GOBLINS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Stony-Voiced Goblins: When this creature enters, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONY_VOICED_GOBLINS,
        "Stony-Voiced Goblins",
        "{1}{B}",
        &["Goblin", "Bard"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Discard {
            player: PlayerRef::EachOpponent,
            count: Some(Amount::Fixed(1)),
        })
        .with_text("When this creature enters, each opponent discards a card."),
    )
}
