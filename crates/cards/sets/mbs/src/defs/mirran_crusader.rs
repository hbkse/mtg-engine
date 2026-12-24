use crate::ids::MIRRAN_CRUSADER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Mirran Crusader: Double strike, protection from black and from green
pub fn card() -> CardDefinition {
    let protection =
        |c: Color| Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(c));
    CardDefinition::creature(
        MIRRAN_CRUSADER,
        "Mirran Crusader",
        "{1}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(protection(Color::Black))
    .with_ability(protection(Color::Green))
}
