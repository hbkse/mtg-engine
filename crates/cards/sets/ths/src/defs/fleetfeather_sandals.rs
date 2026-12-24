use crate::ids::FLEETFEATHER_SANDALS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Fleetfeather Sandals: Equipped creature has flying and haste.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(FLEETFEATHER_SANDALS, "Fleetfeather Sandals", "{2}", "{2}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
