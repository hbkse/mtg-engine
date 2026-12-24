use crate::ids::GUARDIAN_OF_PILGRIMS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Guardian of Pilgrims: When this creature enters, target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_OF_PILGRIMS,
        "Guardian of Pilgrims",
        "{1}{W}",
        &["Spirit", "Cleric"],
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
