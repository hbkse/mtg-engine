use crate::ids::HUNDING_GJORNERSEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Hunding Gjornersen: Rampage 1
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNDING_GJORNERSEN,
        "Hunding Gjornersen",
        "{3}{W}{U}{U}",
        &["Human", "Warrior"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::rampage(1))
}
