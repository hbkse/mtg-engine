use crate::ids::VAMPIRE_OF_THE_DIRE_MOON;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;

// Vampire of the Dire Moon: Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_OF_THE_DIRE_MOON,
        "Vampire of the Dire Moon",
        "{B}",
        &["Vampire"],
        1,
        1,
    )
    .with_keywords(&[Deathtouch, Lifelink])
}
