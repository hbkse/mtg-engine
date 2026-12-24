use crate::ids::JUMBO_CACTUAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jumbo Cactuar: 10,000 Needles — Whenever this creature attacks, it gets +9999/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUMBO_CACTUAR,
        "Jumbo Cactuar",
        "{5}{G}{G}",
        &["Plant"],
        1,
        7,
    )
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::pump_self(9999, 0)).with_text(
            "10,000 Needles — Whenever this creature attacks, it gets +9999/+0 until end of turn.",
        ),
    )
}
