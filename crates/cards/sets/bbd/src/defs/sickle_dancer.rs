use crate::helpers::control_at_least;
use crate::ids::SICKLE_DANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sickle Dancer: Whenever this creature attacks, if your team controls another Warrior, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SICKLE_DANCER,
        "Sickle Dancer",
        "{2}{B}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            control_at_least(
                ObjectFilter::permanent()
                    .subtype("Warrior")
                    .you_control()
                    .other(),
                1,
            ),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever this creature attacks, if your team controls another Warrior, this creature gets +1/+1 until end of turn."),
    )
}
