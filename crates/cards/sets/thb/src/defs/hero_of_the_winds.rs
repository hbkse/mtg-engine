use crate::helpers::*;
use crate::ids::HERO_OF_THE_WINDS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hero of the Winds: Flying
// Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_OF_THE_WINDS,
        "Hero of the Winds",
        "{3}{W}",
        &["Human", "Soldier"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            pump_team(1, 0),
        )
        .with_text("Whenever you cast a spell that targets this creature, creatures you control get +1/+0 until end of turn."),
    )
}
