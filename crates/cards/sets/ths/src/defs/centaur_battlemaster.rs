use crate::helpers::*;
use crate::ids::CENTAUR_BATTLEMASTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Centaur Battlemaster: Heroic — Whenever you cast a spell that targets this creature, put three +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENTAUR_BATTLEMASTER,
        "Centaur Battlemaster",
        "{3}{G}{G}",
        &["Centaur", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            plus_one(Objects::This, 3),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put three +1/+1 counters on this creature."),
    )
}
