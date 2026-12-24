use crate::helpers::*;
use crate::ids::DESPONDENCY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Despondency: Enchant creature
// Enchanted creature gets -2/-0.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DESPONDENCY,
        "Despondency",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -2, -0))
    .with_ability(aura_returns_to_hand())
}
