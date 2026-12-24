use crate::helpers::*;
use crate::ids::SHARED_ROOTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Shared Roots: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHARED_ROOTS, "Shared Roots", "{1}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
}
