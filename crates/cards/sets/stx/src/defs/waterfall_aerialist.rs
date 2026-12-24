use crate::ids::WATERFALL_AERIALIST;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Waterfall Aerialist: Flying
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATERFALL_AERIALIST,
        "Waterfall Aerialist",
        "{3}{U}",
        &["Djinn", "Wizard"],
        3,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{2}", 0))
}
