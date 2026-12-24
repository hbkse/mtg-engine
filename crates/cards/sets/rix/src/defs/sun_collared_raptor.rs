use crate::helpers::*;
use crate::ids::SUN_COLLARED_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sun-Collared Raptor: Trample
// {2}{R}: This creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_COLLARED_RAPTOR,
        "Sun-Collared Raptor",
        "{1}{R}",
        &["Dinosaur"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(vec![mana("{2}{R}")], vec![], Effect::pump_self(3, 0))
            .with_text("{2}{R}: This creature gets +3/+0 until end of turn."),
    )
}
