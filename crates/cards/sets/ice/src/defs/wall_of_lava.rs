use crate::helpers::*;
use crate::ids::WALL_OF_LAVA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wall of Lava: Defender (This creature can't attack.)
// {R}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_LAVA, "Wall of Lava", "{1}{R}{R}", &["Wall"], 1, 3)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 1))
                .with_text("{R}: This creature gets +1/+1 until end of turn."),
        )
}
