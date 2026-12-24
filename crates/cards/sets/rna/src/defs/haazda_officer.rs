use crate::ids::HAAZDA_OFFICER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Haazda Officer: When this creature enters, target creature you control gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAAZDA_OFFICER,
        "Haazda Officer",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            Effect::pump(0, 1, 1),
        )
        .with_text(
            "When this creature enters, target creature you control gets +1/+1 until end of turn.",
        ),
    )
}
