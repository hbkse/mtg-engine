use crate::ids::CARRION_CROW;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Carrion Crow: Flying (This creature can't be blocked except by creatures with flying or reach.)
// This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARRION_CROW,
        "Carrion Crow",
        "{2}{B}",
        &["Zombie", "Bird"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::enters_tapped())
}
