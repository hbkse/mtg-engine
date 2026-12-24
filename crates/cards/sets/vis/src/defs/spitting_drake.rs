use crate::helpers::*;
use crate::ids::SPITTING_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spitting Drake: Flying
// {R}: This creature gets +1/+0 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITTING_DRAKE,
        "Spitting Drake",
        "{3}{R}",
        &["Drake"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated_once_per_turn(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text(
                "{R}: This creature gets +1/+0 until end of turn. Activate only once each turn.",
            ),
    )
}
