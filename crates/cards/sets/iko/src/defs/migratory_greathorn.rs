use crate::helpers::*;
use crate::ids::MIGRATORY_GREATHORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Migratory Greathorn: Mutate {2}{G} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Whenever this creature mutates, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIGRATORY_GREATHORN,
        "Migratory Greathorn",
        "{3}{G}",
        &["Beast"],
        3,
        4,
    )
    .mutate("{2}{G}")
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_text("Whenever this creature mutates, search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
