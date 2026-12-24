use crate::helpers::*;
use crate::ids::PHERES_BAND_THUNDERHOOF;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Pheres-Band Thunderhoof: Heroic — Whenever you cast a spell that targets this creature, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHERES_BAND_THUNDERHOOF,
        "Pheres-Band Thunderhoof",
        "{4}{G}",
        &["Centaur", "Warrior"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put two +1/+1 counters on this creature."),
    )
}
