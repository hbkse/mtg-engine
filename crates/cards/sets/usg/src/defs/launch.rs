use crate::helpers::*;
use crate::ids::LAUNCH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Launch: Enchant creature
// Enchanted creature has flying.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(LAUNCH, "Launch", "{1}{U}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(aura_returns_to_hand())
}
