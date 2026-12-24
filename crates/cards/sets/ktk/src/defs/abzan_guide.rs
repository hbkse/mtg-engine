use crate::ids::ABZAN_GUIDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Abzan Guide: Lifelink / Morph {2}{W}{B}{G}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABZAN_GUIDE,
        "Abzan Guide",
        "{3}{W}{B}{G}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::morph("{2}{W}{B}{G}"))
}
