use crate::ids::URBORG_SHAMBLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color::Black;
use mtg_engine_core::target::ObjectFilter;

// Urborg Shambler: Other black creatures get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URBORG_SHAMBLER,
        "Urborg Shambler",
        "{2}{B}{B}",
        &["Horror"],
        4,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::creature().color(Black).other(),
        -1,
        -1,
    ))
}
