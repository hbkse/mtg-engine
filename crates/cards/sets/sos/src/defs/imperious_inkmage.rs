use crate::ids::IMPERIOUS_INKMAGE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Imperious Inkmage: Vigilance
// When this creature enters, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIOUS_INKMAGE,
        "Imperious Inkmage",
        "{1}{W}{B}",
        &["Orc", "Warlock"],
        3,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::when_enters(Effect::surveil(2)).with_text("When this creature enters, surveil 2."),
    )
}
