use crate::helpers::*;
use crate::ids::SLEEPERS_GUILE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sleeper's Guile: Enchant creature
// Enchanted creature has fear. (It can't be blocked except by artifact creatures and/or black creatures.)
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SLEEPERS_GUILE,
        "Sleeper's Guile",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Fear))
    .with_ability(aura_returns_to_hand())
}
