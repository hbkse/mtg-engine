use crate::ids::MISTHOLLOW_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::FilterZone;

// Misthollow Griffin: Flying
// You may cast this card from exile.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTHOLLOW_GRIFFIN,
        "Misthollow Griffin",
        "{2}{U}{U}",
        &["Griffin"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::may_cast_this_from(FilterZone::Exile))
}
