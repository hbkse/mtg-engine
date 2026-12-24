use crate::ids::DESOLATION_PROWLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Desolation Prowler: Pay 2 life: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESOLATION_PROWLER,
        "Desolation Prowler",
        "{1}{B}",
        &["Wolf"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_once_per_turn(vec![Cost::PayLife(2)], vec![], Effect::pump_self(2, 2))
            .with_text(
                "Pay 2 life: This creature gets +2/+2 until end of turn. Activate only once each turn.",
            ),
    )
}
