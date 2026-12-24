use crate::ids::BURROWING_RAZORMAW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Burrowing Razormaw: When this creature dies, mill four cards. (Put the top four cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURROWING_RAZORMAW,
        "Burrowing Razormaw",
        "{2}{G}",
        &["Beast"],
        4,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(4),
        })
        .with_text("When this creature dies, mill four cards."),
    )
}
