use crate::ids::WINTER_SOLDIER_BUCKY_BARNES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Winter Soldier, Bucky Barnes: Winter Soldier enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINTER_SOLDIER_BUCKY_BARNES,
        "Winter Soldier, Bucky Barnes",
        "{W}",
        &["Human", "Soldier", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::enters_tapped())
}
