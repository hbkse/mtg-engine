use crate::helpers::*;
use crate::ids::TYRANID_PRIME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Tyranid Prime: Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)
// Synapse Creature — Other creatures you control have evolve.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TYRANID_PRIME,
        "Tyranid Prime",
        "{1}{G}{U}",
        &["Tyranid"],
        0,
        4,
    )
    .with_ability(Ability::evolve())
    .with_ability(have(creatures_you_control().other(), Ability::evolve()))
}
