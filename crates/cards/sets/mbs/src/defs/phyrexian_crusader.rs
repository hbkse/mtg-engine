use crate::ids::PHYREXIAN_CRUSADER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Phyrexian Crusader: First strike, protection from red and from white
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    let protection =
        |c: Color| Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(c));
    CardDefinition::creature(
        PHYREXIAN_CRUSADER,
        "Phyrexian Crusader",
        "{1}{B}{B}",
        &["Phyrexian", "Zombie", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Infect])
    .with_ability(protection(Color::Red))
    .with_ability(protection(Color::White))
}
