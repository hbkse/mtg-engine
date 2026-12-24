use crate::helpers::*;
use crate::ids::INFECTIOUS_HORROR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Infectious Horror: Whenever this creature attacks, each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFECTIOUS_HORROR,
        "Infectious Horror",
        "{3}{B}",
        &["Zombie", "Horror"],
        2,
        2,
    )
    .with_ability(
        Ability::when_attacks(lose(2, PlayerRef::EachOpponent))
            .with_text("Whenever this creature attacks, each opponent loses 2 life."),
    )
}
