use crate::ids::WANDERING_EYE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;

// Wandering Eye: Flying
// Players play with their hands revealed.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERING_EYE,
        "Wandering Eye",
        "{2}{U}",
        &["Illusion"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::Any,
        ability: Box::new(StaticAbility::PlayWithHandRevealed),
    }))
}
