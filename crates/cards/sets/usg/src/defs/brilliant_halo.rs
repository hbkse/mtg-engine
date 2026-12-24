use crate::helpers::*;
use crate::ids::BRILLIANT_HALO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Brilliant Halo: Enchant creature
// Enchanted creature gets +1/+2.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BRILLIANT_HALO,
        "Brilliant Halo",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
    .with_ability(aura_returns_to_hand())
}
