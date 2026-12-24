use crate::helpers::*;
use crate::ids::STORMCALLER_OF_KERANOS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stormcaller of Keranos: Haste
// {1}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMCALLER_OF_KERANOS,
        "Stormcaller of Keranos",
        "{2}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(vec![mana("{1}{U}")], vec![], Effect::scry(1))
            .with_text("{1}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
    )
}
