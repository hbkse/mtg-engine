use crate::helpers::*;
use crate::ids::TIDEPOOL_TURTLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tidepool Turtle: {2}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDEPOOL_TURTLE,
        "Tidepool Turtle",
        "{3}{U}",
        &["Turtle"],
        2,
        5,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{U}")], vec![], Effect::scry(1)).with_text(
            "{2}{U}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)",
        ),
    )
}
