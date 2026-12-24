use crate::helpers::*;
use crate::ids::METROPOLIS_SPRITE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Metropolis Sprite: Flying
// {U}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METROPOLIS_SPRITE,
        "Metropolis Sprite",
        "{1}{U}",
        &["Faerie", "Rogue"],
        1,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::pump_self(1, -1))
            .with_text("{U}: This creature gets +1/-1 until end of turn."),
    )
}
