use crate::ids::JWAR_ISLE_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Jwar Isle Avenger: Surge {2}{U} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JWAR_ISLE_AVENGER,
        "Jwar Isle Avenger",
        "{4}{U}",
        &["Sphinx"],
        3,
        3,
    )
    .with_ability(Ability::surge("{2}{U}"))
    .with_keywords(&[Keyword::Flying])
}
