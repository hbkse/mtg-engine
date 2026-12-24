use crate::helpers::*;
use crate::ids::PHALANX_LEADER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Phalanx Leader: Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHALANX_LEADER,
        "Phalanx Leader",
        "{W}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control())),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on each creature you control."),
    )
}
