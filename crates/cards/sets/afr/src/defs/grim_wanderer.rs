use crate::ids::GRIM_WANDERER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Grim Wanderer: Flash
// Tragic Backstory — Cast this spell only if a creature died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIM_WANDERER,
        "Grim Wanderer",
        "{1}{B}",
        &["Goblin", "Warlock"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::CastOnly(Condition::creature_died_this_turn()))
}
