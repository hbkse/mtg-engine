use crate::ids::WIND_KIN_RAIDERS;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Wind-Kin Raiders: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WIND_KIN_RAIDERS,
        "Wind-Kin Raiders",
        "{4}{U}{U}",
        &["Human", "Artificer"],
        4,
        3,
    )
    .with_ability(Ability::improvise())
    .with_keywords(&[Flying])
}
