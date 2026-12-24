use crate::helpers::*;
use crate::ids::WALL_OF_OPPOSITION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wall of Opposition: Defender
// {1}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_OPPOSITION,
        "Wall of Opposition",
        "{3}{R}{R}",
        &["Wall"],
        0,
        6,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}: This creature gets +1/+0 until end of turn."),
    )
}
