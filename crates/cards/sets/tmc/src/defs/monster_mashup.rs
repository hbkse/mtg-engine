use crate::helpers::*;
use crate::ids::MONSTER_MASHUP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Monster Mashup: Reach (This creature can block creatures with flying.)
// Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONSTER_MASHUP,
        "Monster Mashup",
        "{3}{R}",
        &["Werewolf", "Fish", "Zombie", "Vampire"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Menace])
}
