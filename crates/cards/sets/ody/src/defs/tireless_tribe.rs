use crate::ids::TIRELESS_TRIBE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tireless Tribe: Discard a card: This creature gets +0/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIRELESS_TRIBE,
        "Tireless Tribe",
        "{W}",
        &["Human", "Nomad"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![Cost::DiscardCard], vec![], Effect::pump_self(0, 4))
            .with_text("Discard a card: This creature gets +0/+4 until end of turn."),
    )
}
