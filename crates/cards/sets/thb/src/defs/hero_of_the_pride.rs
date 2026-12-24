use crate::helpers::*;
use crate::ids::HERO_OF_THE_PRIDE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hero of the Pride: Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_OF_THE_PRIDE,
        "Hero of the Pride",
        "{1}{W}",
        &["Cat", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            pump_team(1, 0),
        )
        .with_text("Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn."),
    )
}
