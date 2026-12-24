use crate::ids::CRUSADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Crusade: White creatures get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRUSADE, "Crusade", "{W}{W}").with_ability(Ability::anthem(
        ObjectFilter::creature().color(Color::White),
        1,
        1,
    ))
}
