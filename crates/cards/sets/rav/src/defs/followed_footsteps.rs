use crate::helpers::*;
use crate::ids::FOLLOWED_FOOTSTEPS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Followed Footsteps: Enchant creature
// At the beginning of your upkeep, create a token that's a copy of enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FOLLOWED_FOOTSTEPS,
        "Followed Footsteps",
        "{3}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            token_copy(Objects::Attached, CopyExceptions::default()),
        )
        .with_text(
            "At the beginning of your upkeep, create a token that's a copy of enchanted creature.",
        ),
    )
}
