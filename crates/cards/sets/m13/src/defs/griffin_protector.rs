use crate::helpers::*;
use crate::ids::GRIFFIN_PROTECTOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Griffin Protector: Flying
// Whenever another creature you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIFFIN_PROTECTOR,
        "Griffin Protector",
        "{3}{W}",
        &["Griffin"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever another creature you control enters, this creature gets +1/+1 until end of turn."),
    )
}
