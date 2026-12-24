use crate::ids::DEFENDER_OF_LAW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Defender of Law: Flash
// Protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFENDER_OF_LAW,
        "Defender of Law",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
