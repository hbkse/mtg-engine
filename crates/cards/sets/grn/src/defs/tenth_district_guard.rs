use crate::ids::TENTH_DISTRICT_GUARD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tenth District Guard: When this creature enters, target creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENTH_DISTRICT_GUARD,
        "Tenth District Guard",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 0, 1),
        )
        .with_text("When this creature enters, target creature gets +0/+1 until end of turn."),
    )
}
