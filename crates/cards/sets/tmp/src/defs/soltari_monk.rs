use crate::ids::SOLTARI_MONK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Soltari Monk: Protection from black
// Shadow (This creature can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLTARI_MONK,
        "Soltari Monk",
        "{W}{W}",
        &["Soltari", "Monk", "Cleric"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_keywords(&[Keyword::Shadow])
}
