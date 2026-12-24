use crate::ids::RAFF_CAPASHEN_SHIPS_MAGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Raff Capashen, Ship's Mage: Flash
// Flying
// You may cast historic spells as though they had flash. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAFF_CAPASHEN_SHIPS_MAGE,
        "Raff Capashen, Ship's Mage",
        "{2}{W}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell().historic(),
    }))
}
