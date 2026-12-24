use crate::ids::NABAN_DEAN_OF_ITERATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Naban, Dean of Iteration: If a Wizard you control entering causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NABAN_DEAN_OF_ITERATION,
        "Naban, Dean of Iteration",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .legendary()
    // Rule 603.2d.
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::enters(ObjectFilter::permanent().subtype("Wizard").you_control()),
        ),
    ))
}
