use crate::ids::VAMPIRE_CHAMPION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Vampire Champion: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_CHAMPION,
        "Vampire Champion",
        "{3}{B}",
        &["Vampire", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
}
