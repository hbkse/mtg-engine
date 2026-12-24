use crate::ids::WINGED_COATL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Winged Coatl: Flash (You may cast this spell any time you could cast an instant.)
// Flying
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WINGED_COATL, "Winged Coatl", "{1}{G}{U}", &["Snake"], 1, 1)
        .with_keywords(&[Keyword::Flash, Keyword::Flying, Keyword::Deathtouch])
}
