use crate::helpers::creatures_you_control;
use crate::ids::INTREPID_RABBIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Intrepid Rabbit: Offspring {1} (You may pay an additional {1} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// When this creature enters, target creature you control gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTREPID_RABBIT,
        "Intrepid Rabbit",
        "{2}{W}",
        &["Rabbit", "Soldier"],
        3,
        2,
    )
    .offspring("{1}")
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::pump(0, 1, 1),
        )
        .with_text(
            "When this creature enters, target creature you control gets +1/+1 until end of turn.",
        ),
    )
}
