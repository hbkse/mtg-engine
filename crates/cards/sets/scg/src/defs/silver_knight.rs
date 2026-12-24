use crate::ids::SILVER_KNIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Silver Knight: First strike, protection from red
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVER_KNIGHT,
        "Silver Knight",
        "{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
}
