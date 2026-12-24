use crate::helpers::*;
use crate::ids::THUNDER_WALL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thunder Wall: Defender (This creature can't attack.)
// Flying
// {U}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THUNDER_WALL, "Thunder Wall", "{1}{U}{U}", &["Wall"], 0, 2)
        .with_keywords(&[Keyword::Defender, Keyword::Flying])
        .with_ability(
            Ability::activated(vec![mana("{U}")], vec![], Effect::pump_self(1, 1))
                .with_text("{U}: This creature gets +1/+1 until end of turn."),
        )
}
