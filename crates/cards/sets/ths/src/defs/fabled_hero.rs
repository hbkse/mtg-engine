use crate::helpers::*;
use crate::ids::FABLED_HERO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Fabled Hero: Double strike
// Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FABLED_HERO,
        "Fabled Hero",
        "{1}{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it."),
    )
}
