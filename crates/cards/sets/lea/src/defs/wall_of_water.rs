use crate::helpers::*;
use crate::ids::WALL_OF_WATER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wall of Water: Defender (This creature can't attack.)
// {U}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_WATER, "Wall of Water", "{1}{U}{U}", &["Wall"], 0, 5)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(vec![mana("{U}")], vec![], Effect::pump_self(1, 0))
                .with_text("{U}: This creature gets +1/+0 until end of turn."),
        )
}
