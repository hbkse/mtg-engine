use crate::ids::IMPROVISED_ARMOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Improvised Armor: Enchant creature
// Enchanted creature gets +2/+5.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        IMPROVISED_ARMOR,
        "Improvised Armor",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 5))
    .with_ability(Ability::cycling("{3}"))
}
