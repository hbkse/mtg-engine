use crate::ids::CITANUL_CENTAURS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Citanul Centaurs: Shroud (This creature can't be the target of spells or abilities.)
// Echo {3}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CITANUL_CENTAURS,
        "Citanul Centaurs",
        "{3}{G}",
        &["Centaur"],
        6,
        3,
    )
    .with_keywords(&[Keyword::Shroud])
    .with_ability(Ability::echo("{3}{G}"))
}
