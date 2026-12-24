use crate::ids::KINSBAILE_SKIRMISHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Kinsbaile Skirmisher: When this creature enters, target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINSBAILE_SKIRMISHER,
        "Kinsbaile Skirmisher",
        "{1}{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("When this creature enters, target creature gets +1/+1 until end of turn."),
    )
}
