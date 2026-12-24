use crate::helpers::*;
use crate::ids::HERO_OF_THE_GAMES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hero of the Games: Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_OF_THE_GAMES,
        "Hero of the Games",
        "{2}{R}",
        &["Human", "Soldier"],
        3,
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
