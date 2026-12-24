use crate::ids::JUNGLE_WEAVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Jungle Weaver: Reach (This creature can block creatures with flying.)
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNGLE_WEAVER,
        "Jungle Weaver",
        "{5}{G}{G}",
        &["Spider"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::cycling("{2}"))
}
