use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// "A 1/1 colorless Pilot creature token with 'This token saddles Mounts
/// and crews Vehicles as though its power were 2 greater.'"
pub fn token() -> CardDefinition {
    creature("Pilot", &[], &["Pilot"], 1, 1).with_ability(Ability::Static(
        StaticAbility::crews_and_saddles_as_though_power_greater(ObjectFilter::attached_self(), 2),
    ))
}
