use crate::ids::AERATHI_BERSERKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Aerathi Berserker: Rampage 3
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERATHI_BERSERKER,
        "Aerathi Berserker",
        "{2}{R}{R}{R}",
        &["Human", "Berserker"],
        2,
        4,
    )
    .with_ability(Ability::rampage(3))
}
