use crate::ids::MERFOLK_FALCONER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Merfolk Falconer: Flying
// Whenever you cast a kicked spell, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_FALCONER,
        "Merfolk Falconer",
        "{3}{U}{U}",
        &["Merfolk", "Wizard"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().kicked()),
            vec![],
            Effect::scry(2),
        )
        .with_text("Whenever you cast a kicked spell, scry 2."),
    )
}
