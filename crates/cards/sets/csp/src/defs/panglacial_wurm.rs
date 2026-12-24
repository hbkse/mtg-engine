use crate::ids::PANGLACIAL_WURM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Panglacial Wurm: Trample
// While you're searching your library, you may cast this card from your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PANGLACIAL_WURM,
        "Panglacial Wurm",
        "{5}{G}{G}",
        &["Wurm"],
        9,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::CastWhileSearchingLibrary))
}
