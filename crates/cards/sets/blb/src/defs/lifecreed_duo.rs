use crate::helpers::*;
use crate::ids::LIFECREED_DUO;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lifecreed Duo: Flying
// Whenever another creature you control enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIFECREED_DUO,
        "Lifecreed Duo",
        "{1}{W}",
        &["Bat", "Bird"],
        1,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::gain_life(1))
            .with_text("Whenever another creature you control enters, you gain 1 life."),
    )
}
