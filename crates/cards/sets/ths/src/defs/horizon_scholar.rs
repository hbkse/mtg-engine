use crate::ids::HORIZON_SCHOLAR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Horizon Scholar: Flying
// When this creature enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORIZON_SCHOLAR,
        "Horizon Scholar",
        "{5}{U}",
        &["Sphinx"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
    )
}
