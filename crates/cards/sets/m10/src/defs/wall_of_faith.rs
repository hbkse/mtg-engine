use crate::helpers::*;
use crate::ids::WALL_OF_FAITH;
use mtg_engine_core::ability::{Ability, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wall of Faith: Defender (This creature can't attack.)
// {W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_FAITH, "Wall of Faith", "{3}{W}", &["Wall"], 0, 5)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
                .with_text("{W}: This creature gets +0/+1 until end of turn."),
        )
}
