use crate::ids::CROW_OF_DARK_TIDINGS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Crow of Dark Tidings: Flying. When this creature enters or dies, mill two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROW_OF_DARK_TIDINGS,
        "Crow of Dark Tidings",
        "{2}{B}",
        &["Zombie", "Bird"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::when_enters(Effect::Mill {
        player: PlayerRef::Controller,
        count: Amount::Fixed(2),
    }).with_text("When this creature enters or dies, mill two cards. (Put the top two cards of your library into your graveyard.)"))
    .with_ability(Ability::when_dies(Effect::Mill {
        player: PlayerRef::Controller,
        count: Amount::Fixed(2),
    }).with_text("When this creature enters or dies, mill two cards. (Put the top two cards of your library into your graveyard.)"))
}
