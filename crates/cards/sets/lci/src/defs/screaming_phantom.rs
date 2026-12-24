use crate::ids::SCREAMING_PHANTOM;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Screaming Phantom: Flying
// Whenever this creature attacks, mill a card. (Put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREAMING_PHANTOM,
        "Screaming Phantom",
        "{2}{B}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_attacks(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(1),
        })
        .with_text("Whenever this creature attacks, mill a card."),
    )
}
