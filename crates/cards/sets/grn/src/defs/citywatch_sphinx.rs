use crate::ids::CITYWATCH_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Citywatch Sphinx: Flying
// When this creature dies, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CITYWATCH_SPHINX,
        "Citywatch Sphinx",
        "{5}{U}",
        &["Sphinx"],
        5,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_dies(Effect::surveil(2)).with_text("When this creature dies, surveil 2."),
    )
}
