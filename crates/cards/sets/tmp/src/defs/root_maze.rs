use crate::ids::ROOT_MAZE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Root Maze: Artifacts and lands enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROOT_MAZE, "Root Maze", "{G}").with_ability(Ability::Static(
        // Rule 614.1d: a replacement on how they enter, whoever controls them.
        StaticAbility::EntersTapped {
            filter: ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Land]),
        },
    ))
}
