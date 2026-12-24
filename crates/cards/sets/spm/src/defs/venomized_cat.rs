use crate::ids::VENOMIZED_CAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Venomized Cat: Deathtouch
// When this creature enters, mill two cards. (Put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENOMIZED_CAT,
        "Venomized Cat",
        "{2}{B}",
        &["Symbiote", "Cat", "Villain"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(2),
        })
        .with_text("When this creature enters, mill two cards."),
    )
}
