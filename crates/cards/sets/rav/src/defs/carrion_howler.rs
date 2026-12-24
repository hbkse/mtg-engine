use crate::ids::CARRION_HOWLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Carrion Howler: Pay 1 life: This creature gets +2/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARRION_HOWLER,
        "Carrion Howler",
        "{3}{B}",
        &["Zombie", "Wolf"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![Cost::PayLife(1)], vec![], Effect::pump_self(2, -1))
            .with_text("Pay 1 life: This creature gets +2/-1 until end of turn."),
    )
}
