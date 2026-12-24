use crate::ids::MARCHESAS_EMISSARY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Marchesa's Emissary: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARCHESAS_EMISSARY,
        "Marchesa's Emissary",
        "{3}{U}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(Ability::dethrone())
}
