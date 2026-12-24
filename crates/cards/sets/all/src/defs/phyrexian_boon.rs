use crate::ids::PHYREXIAN_BOON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Boon: Enchant creature
// Enchanted creature gets +2/+1 as long as it's black. Otherwise, it gets -1/-2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PHYREXIAN_BOON,
        "Phyrexian Boon",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::attached().color(Color::Black),
        2,
        1,
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::attached().not_color(Color::Black),
        -1,
        -2,
    ))
}
