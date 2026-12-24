use crate::ids::SICKEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sicken: Enchant creature
// Enchanted creature gets -1/-1.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(SICKEN, "Sicken", "{B}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), -1, -1))
        .with_ability(Ability::cycling("{2}"))
}
