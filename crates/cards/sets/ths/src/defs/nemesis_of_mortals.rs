use crate::helpers::*;
use crate::ids::NEMESIS_OF_MORTALS;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;

// Nemesis of Mortals: This spell costs {1} less to cast for each creature card in your graveyard.
// {7}{G}{G}: Monstrosity 5. This ability costs {1} less to activate for each creature card in your graveyard. (If this creature isn't monstrous, put five +1/+1 counters on it and it becomes monstrous.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEMESIS_OF_MORTALS,
        "Nemesis of Mortals",
        "{4}{G}{G}",
        &["Snake"],
        5,
        5,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(creature_card_in_your_graveyard()),
        condition: None,
    })
    .with_ability(Ability::Activated(ActivatedAbility {
        costs_less: Some(count(creature_card_in_your_graveyard())),
        text: Some("{7}{G}{G}: Monstrosity 5. This ability costs {1} less to activate for each creature card in your graveyard.".to_string()),
        ..ActivatedAbility::monstrosity(5, "{7}{G}{G}")
    }))
}
