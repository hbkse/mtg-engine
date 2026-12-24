use crate::ids::SYNDICATE_MESSENGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Syndicate Messenger: Flying
// Afterlife 1 (When this creature dies, create a 1/1 white and black Spirit creature token with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNDICATE_MESSENGER,
        "Syndicate Messenger",
        "{3}{W}",
        &["Bird"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::afterlife(1))
}
