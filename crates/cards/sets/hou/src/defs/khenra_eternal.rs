use crate::ids::KHENRA_ETERNAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
// Afflict 1 (Whenever this creature becomes blocked, defending player loses 1 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHENRA_ETERNAL,
        "Khenra Eternal",
        "{1}{B}",
        &["Zombie", "Jackal", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::afflict(1))
}
