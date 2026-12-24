use crate::ids::CUTTHROAT_CONTENDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cutthroat Contender: Pay 1 life: This creature gets +1/+0 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUTTHROAT_CONTENDER,
        "Cutthroat Contender",
        "{B}",
        &["Vampire", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_once_per_turn(
            vec![Cost::PayLife(1)],
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text("Pay 1 life: This creature gets +1/+0 until end of turn. Activate only once each turn."),
    )
}
