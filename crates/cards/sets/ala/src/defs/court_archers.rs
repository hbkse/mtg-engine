use crate::ids::COURT_ARCHERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Court Archers: Reach (This creature can block creatures with flying.)
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COURT_ARCHERS,
        "Court Archers",
        "{2}{G}",
        &["Human", "Archer"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::exalted())
}
