use crate::helpers::*;
use crate::ids::OBSESSIVE_SKINNER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Obsessive Skinner: When this creature enters, put a +1/+1 counter on target creature.
// Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBSESSIVE_SKINNER,
        "Obsessive Skinner",
        "{1}{G}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_one(Objects::Target(0), 1),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            delirium(),
            vec![TargetSpec::creature()],
            plus_one(Objects::Target(0), 1),
        )
        .with_text("Delirium — At the beginning of each opponent's upkeep, if there are four or more card types among cards in your graveyard, put a +1/+1 counter on target creature."),
    )
}
