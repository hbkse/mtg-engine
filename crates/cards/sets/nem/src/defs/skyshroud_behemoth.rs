use crate::ids::SKYSHROUD_BEHEMOTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Skyshroud Behemoth: Fading 2 (This creature enters with two fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_BEHEMOTH,
        "Skyshroud Behemoth",
        "{5}{G}{G}",
        &["Beast"],
        10,
        10,
    )
    .fading(2)
    .with_ability(Ability::enters_tapped())
}
