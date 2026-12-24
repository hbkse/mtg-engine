use crate::ids::DEATHCAP_MARIONETTE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Deathcap Marionette: Deathtouch
// When this creature enters, you may mill two cards. (You may put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHCAP_MARIONETTE,
        "Deathcap Marionette",
        "{1}{B}",
        &["Fungus"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            }),
        })
        .with_text("When this creature enters, you may mill two cards."),
    )
}
