use crate::ids::TELEPATHY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ControllerFilter;

// Telepathy: Your opponents play with their hands revealed.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TELEPATHY, "Telepathy", "{U}").with_ability(Ability::Static(
        StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(StaticAbility::PlayWithHandRevealed),
        },
    ))
}
