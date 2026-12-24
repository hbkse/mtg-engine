use crate::ids::GRENZOS_CUTTHROAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Grenzo's Cutthroat: First strike
// Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRENZOS_CUTTHROAT,
        "Grenzo's Cutthroat",
        "{1}{R}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::dethrone())
}
