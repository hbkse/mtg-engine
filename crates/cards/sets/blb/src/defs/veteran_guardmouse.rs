use crate::helpers::*;
use crate::ids::VETERAN_GUARDMOUSE;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Veteran Guardmouse: Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, it gets +1/+0 and gains first strike until end of turn. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_GUARDMOUSE,
        "Veteran Guardmouse",
        "{3}{R/W}",
        &["Mouse", "Soldier"],
        3,
        4,
    )
    .with_ability(valiant(
        vec![],
        Effect::seq(vec![
            Effect::pump_self(1, 0),
            Effect::gain_keyword(Objects::This, FirstStrike),
            Effect::scry(1),
        ]),
        "Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, it gets +1/+0 and gains first strike until end of turn. Scry 1.",
    ))
}
