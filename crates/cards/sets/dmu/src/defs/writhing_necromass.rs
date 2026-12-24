use crate::helpers::*;
use crate::ids::WRITHING_NECROMASS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Writhing Necromass: This spell costs {1} less to cast for each creature card in your graveyard.
// Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRITHING_NECROMASS,
        "Writhing Necromass",
        "{6}{B}",
        &["Zombie", "Giant"],
        5,
        5,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(creature_card_in_your_graveyard()),
        condition: None,
    })
    .with_keywords(&[Deathtouch])
}
