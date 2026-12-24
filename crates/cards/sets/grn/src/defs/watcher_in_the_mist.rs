use crate::ids::WATCHER_IN_THE_MIST;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Watcher in the Mist: Flying
// When this creature enters, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHER_IN_THE_MIST,
        "Watcher in the Mist",
        "{3}{U}{U}",
        &["Spirit"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::surveil(2)).with_text("When this creature enters, surveil 2."),
    )
}
