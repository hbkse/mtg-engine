use crate::helpers::*;
use crate::ids::DOMINION_SUPERVISOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Dominion Supervisor: When this creature enters, put a +1/+1 counter on target creature.
// Creatures you control with counters on them have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOMINION_SUPERVISOR,
        "Dominion Supervisor",
        "{2}{G}",
        &["Vorta", "Doctor"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().with_any_counter(),
        Keyword::Trample,
    ))
}
