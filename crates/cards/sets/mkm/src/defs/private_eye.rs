use crate::ids::PRIVATE_EYE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Private Eye: Other Detectives you control get +1/+1.
// Whenever you draw your second card each turn, target Detective can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIVATE_EYE,
        "Private Eye",
        "{1}{W}{U}",
        &["Homunculus", "Detective"],
        3,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Detective")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Detective"),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("Whenever you draw your second card each turn, target Detective can't be blocked this turn."),
    )
}
