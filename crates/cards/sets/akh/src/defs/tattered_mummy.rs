use crate::helpers::*;
use crate::ids::TATTERED_MUMMY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Tattered Mummy: When this creature dies, each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TATTERED_MUMMY,
        "Tattered Mummy",
        "{1}{B}",
        &["Zombie", "Jackal"],
        1,
        2,
    )
    .with_ability(
        Ability::when_dies(lose(2, PlayerRef::EachOpponent))
            .with_text("When this creature dies, each opponent loses 2 life."),
    )
}
