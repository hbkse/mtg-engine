use crate::ids::UNHALLOWED_PHALANX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Unhallowed Phalanx: This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNHALLOWED_PHALANX,
        "Unhallowed Phalanx",
        "{4}{B}",
        &["Zombie", "Soldier"],
        1,
        13,
    )
    .with_ability(Ability::enters_tapped())
}
