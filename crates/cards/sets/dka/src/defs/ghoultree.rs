use crate::helpers::*;
use crate::ids::GHOULTREE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Ghoultree: This spell costs {1} less to cast for each creature card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOULTREE,
        "Ghoultree",
        "{7}{G}",
        &["Zombie", "Treefolk"],
        10,
        10,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(creature_card_in_your_graveyard()),
        condition: None,
    })
}
