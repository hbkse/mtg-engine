use crate::ids::SWIFT_SPINNER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Swift Spinner: Flash (You may cast this spell any time you could cast an instant.)
// Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SWIFT_SPINNER, "Swift Spinner", "{3}{G}", &["Spider"], 2, 3)
        .with_keywords(&[Keyword::Flash, Keyword::Reach])
}
