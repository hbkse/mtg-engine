use crate::ids::RHOX_CHARGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Rhox Charger: Trample
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_CHARGER,
        "Rhox Charger",
        "{3}{G}",
        &["Rhino", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::exalted())
}
