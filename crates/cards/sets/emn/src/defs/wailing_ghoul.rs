use crate::ids::WAILING_GHOUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Wailing Ghoul: When this creature enters, mill two cards. (Put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAILING_GHOUL, "Wailing Ghoul", "{1}{B}", &["Zombie"], 1, 3)
        .with_ability(
            Ability::when_enters(Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            })
            .with_text("When this creature enters, mill two cards."),
        )
}
