use crate::ids::DREAD_OF_NIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Dread of Night: White creatures get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DREAD_OF_NIGHT, "Dread of Night", "{B}").with_ability(
        Ability::anthem(ObjectFilter::creature().color(Color::White), -1, -1),
    )
}
