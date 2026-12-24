use crate::ids::FAERIE_SEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Faerie Seer: Flying
// When this creature enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_SEER,
        "Faerie Seer",
        "{U}",
        &["Faerie", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
    )
}
