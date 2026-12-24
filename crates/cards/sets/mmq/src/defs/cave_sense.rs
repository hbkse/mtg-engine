use crate::ids::CAVE_SENSE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cave Sense: Enchant creature
// Enchanted creature gets +1/+1 and has mountainwalk.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CAVE_SENSE, "Cave Sense", "{1}{R}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::Mountainwalk,
        ))
}
