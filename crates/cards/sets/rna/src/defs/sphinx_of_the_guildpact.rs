use crate::ids::SPHINX_OF_THE_GUILDPACT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;
// Sphinx of the Guildpact: Sphinx of the Guildpact is all colors.
// Flying
// Hexproof from monocolored (This creature can't be the target of monocolored spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_THE_GUILDPACT,
        "Sphinx of the Guildpact",
        "{7}",
        &["Sphinx"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_color_indicator(&[
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ])
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::HexproofFrom(
        ObjectFilter::in_zone(FilterZone::Any).monocolored(),
    ))
}
