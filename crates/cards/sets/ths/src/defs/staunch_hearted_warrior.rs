use crate::helpers::*;
use crate::ids::STAUNCH_HEARTED_WARRIOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Staunch-Hearted Warrior: Heroic — Whenever you cast a spell that targets this creature, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAUNCH_HEARTED_WARRIOR,
        "Staunch-Hearted Warrior",
        "{3}{G}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put two +1/+1 counters on this creature."),
    )
}
