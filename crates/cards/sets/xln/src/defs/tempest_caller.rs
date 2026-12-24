use crate::ids::TEMPEST_CALLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tempest Caller: When this creature enters, tap all creatures target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPEST_CALLER,
        "Tempest Caller",
        "{2}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::Tap(Objects::Matching(
                ObjectFilter::creature().controlled_by_target(0),
            )),
        )
        .with_text("When this creature enters, tap all creatures target opponent controls."),
    )
}
