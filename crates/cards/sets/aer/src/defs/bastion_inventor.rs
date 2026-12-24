use crate::ids::BASTION_INVENTOR;
use mtg_engine_core::ability::{Ability, Keyword::Hexproof};
use mtg_engine_core::card::CardDefinition;

// Bastion Inventor: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASTION_INVENTOR,
        "Bastion Inventor",
        "{5}{U}",
        &["Vedalken", "Artificer"],
        4,
        4,
    )
    .with_ability(Ability::improvise())
    .with_keywords(&[Hexproof])
}
