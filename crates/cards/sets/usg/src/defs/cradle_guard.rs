use crate::ids::CRADLE_GUARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Cradle Guard: Trample
// Echo {1}{G}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRADLE_GUARD,
        "Cradle Guard",
        "{1}{G}{G}",
        &["Treefolk"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::echo("{1}{G}{G}"))
}
