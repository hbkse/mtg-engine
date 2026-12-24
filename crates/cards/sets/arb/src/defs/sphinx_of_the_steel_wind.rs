use crate::ids::SPHINX_OF_THE_STEEL_WIND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Sphinx of the Steel Wind: Flying, first strike, vigilance, lifelink, protection from red and from green
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_THE_STEEL_WIND,
        "Sphinx of the Steel Wind",
        "{5}{W}{U}{B}",
        &["Sphinx"],
        6,
        6,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Lifelink,
    ])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
    ))
}
