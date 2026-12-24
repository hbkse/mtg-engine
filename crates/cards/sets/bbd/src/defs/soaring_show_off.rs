use crate::ids::SOARING_SHOW_OFF;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Soaring Show-Off: Flying
// When this creature enters, each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOARING_SHOW_OFF,
        "Soaring Show-Off",
        "{2}{U}",
        &["Bird", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::DrawCards {
                player: PlayerRef::ThatPlayer,
                count: Amount::Fixed(1),
            }),
        })
        .with_text("When this creature enters, each player draws a card."),
    )
}
