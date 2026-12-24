use crate::ids::CLOAKED_SIREN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Cloaked Siren: Flash (You may cast this spell any time you could cast an instant.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOAKED_SIREN, "Cloaked Siren", "{3}{U}", &["Siren"], 3, 2)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
}
