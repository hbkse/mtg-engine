use crate::helpers::*;
use crate::ids::MUTANT_TOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Mutant Town: This land enters tapped.
// When this land enters, you gain 1 life.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    gain_land(MUTANT_TOWN, "Mutant Town", [Green, Blue])
}
