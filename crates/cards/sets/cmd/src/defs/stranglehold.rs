use crate::helpers::*;
use crate::ids::STRANGLEHOLD;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;

// Stranglehold: Your opponents can't search libraries.
// If an opponent would begin an extra turn, that player skips that turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STRANGLEHOLD, "Stranglehold", "{3}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_search_libraries(
            Who::Opponent,
        )))
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(StaticAbility::SkipExtraTurns),
        }))
}
