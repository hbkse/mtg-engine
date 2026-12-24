use crate::ids::RAZORCLAW_BEAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Razorclaw Bear: Whenever this creature becomes blocked, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORCLAW_BEAR,
        "Razorclaw Bear",
        "{2}{G}{G}",
        &["Bear"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Whenever this creature becomes blocked, it gets +2/+2 until end of turn."),
    )
}
