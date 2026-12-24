use crate::ids::CHARGING_PALADIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Charging Paladin: Whenever this creature attacks, it gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARGING_PALADIN,
        "Charging Paladin",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::pump_self(0, 3))
            .with_text("Whenever this creature attacks, it gets +0/+3 until end of turn."),
    )
}
