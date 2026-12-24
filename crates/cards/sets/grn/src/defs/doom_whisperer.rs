use crate::ids::DOOM_WHISPERER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Doom Whisperer: Flying, trample
// Pay 2 life: Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOM_WHISPERER,
        "Doom Whisperer",
        "{3}{B}{B}",
        &["Nightmare", "Demon"],
        6,
        6,
    )
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::activated(vec![Cost::PayLife(2)], vec![], Effect::surveil(2))
            .with_text("Pay 2 life: Surveil 2."),
    )
}
