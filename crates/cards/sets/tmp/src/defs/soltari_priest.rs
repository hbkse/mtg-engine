use crate::ids::SOLTARI_PRIEST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Soltari Priest: Protection from red
// Shadow (This creature can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLTARI_PRIEST,
        "Soltari Priest",
        "{W}{W}",
        &["Soltari", "Cleric"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_keywords(&[Keyword::Shadow])
}
