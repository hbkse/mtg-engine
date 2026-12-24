use crate::helpers::*;
use crate::ids::DRAGON_HATCHLING;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dragon Hatchling: Flying
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_HATCHLING,
        "Dragon Hatchling",
        "{1}{R}",
        &["Dragon"],
        0,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
