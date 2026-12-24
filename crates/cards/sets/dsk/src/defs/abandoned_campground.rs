use crate::helpers::*;
use crate::ids::ABANDONED_CAMPGROUND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Abandoned Campground: This land enters tapped unless a player has 13 or less life.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    thirteen_life_land(ABANDONED_CAMPGROUND, "Abandoned Campground", [White, Blue])
}
