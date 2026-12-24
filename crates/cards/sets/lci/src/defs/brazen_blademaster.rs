use crate::helpers::*;
use crate::ids::BRAZEN_BLADEMASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Brazen Blademaster: Whenever this creature attacks while you control two or more artifacts, it gets +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAZEN_BLADEMASTER,
        "Brazen Blademaster",
        "{2}{R}",
        &["Orc", "Pirate"],
        2,
        3,
    )
    .with_ability(
        // Rule 603.2: "while" is checked as it attacks, not again on
        // resolution.
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::this_attacks()),
                condition: control_at_least(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    2,
                ),
            },
            vec![],
            Effect::pump_self(2, 1),
        )
        .with_text("Whenever this creature attacks while you control two or more artifacts, it gets +2/+1 until end of turn."),
    )
}
