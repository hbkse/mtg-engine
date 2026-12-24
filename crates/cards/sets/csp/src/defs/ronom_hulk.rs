use crate::ids::RONOM_HULK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Ronom Hulk: Protection from snow
// Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RONOM_HULK, "Ronom Hulk", "{4}{G}", &["Beast"], 5, 6)
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).supertype(Supertype::Snow),
        ))
        .with_ability(Ability::cumulative_upkeep("{1}"))
}
