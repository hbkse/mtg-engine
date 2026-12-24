use crate::helpers::*;
use crate::ids::BATTLEFIELD_BUTCHER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Battlefield Butcher: {5}, {T}: Each opponent loses 2 life. This ability costs {1} less to activate for each creature card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEFIELD_BUTCHER,
        "Battlefield Butcher",
        "{2}{B}",
        &["Human", "Soldier"],
        1,
        4,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(count(creature_card_in_your_graveyard())),
            ..ActivatedAbility::new(
                vec![mana("{5}"), Cost::Tap],
                vec![],
                lose(2, PlayerRef::EachOpponent),
            )
        })
        .with_text("{5}, {T}: Each opponent loses 2 life. This ability costs {1} less to activate for each creature card in your graveyard."),
    )
}
