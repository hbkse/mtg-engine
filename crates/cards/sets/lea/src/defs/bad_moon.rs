use crate::ids::BAD_MOON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color::Black;
use mtg_engine_core::target::ObjectFilter;

// Bad Moon: Black creatures get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BAD_MOON, "Bad Moon", "{1}{B}").with_ability(Ability::anthem(
        ObjectFilter::creature().color(Black),
        1,
        1,
    ))
}
