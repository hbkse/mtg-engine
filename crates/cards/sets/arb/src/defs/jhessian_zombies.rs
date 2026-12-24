use crate::ids::JHESSIAN_ZOMBIES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Jhessian Zombies: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Islandcycling {2}, swampcycling {2} ({2}, Discard this card: Search your library for an Island or Swamp card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHESSIAN_ZOMBIES,
        "Jhessian Zombies",
        "{4}{U}{B}",
        &["Zombie"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(Ability::typecycling("Island", "{2}"))
    .with_ability(Ability::typecycling("Swamp", "{2}"))
}
