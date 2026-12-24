use crate::helpers::*;
use crate::ids::SEASONED_WARRENGUARD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Seasoned Warrenguard: Whenever this creature attacks while you control a token, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEASONED_WARRENGUARD,
        "Seasoned Warrenguard",
        "{W}",
        &["Rabbit", "Warrior"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: you_control_one(ObjectFilter::permanent().you_control().token(true)),
            },
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever this creature attacks while you control a token, this creature gets +2/+0 until end of turn."),
    )
}
