use crate::helpers::*;
use crate::ids::STALWART_VALKYRIE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;

// Stalwart Valkyrie: You may pay {1}{W} and exile a creature card from your graveyard rather than pay this spell's mana cost.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALWART_VALKYRIE,
        "Stalwart Valkyrie",
        "{3}{W}",
        &["Angel", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::AlternativeCost {
        cost: cost("{1}{W}"),
        condition: None,
        additional: vec![Cost::ExileMatching(creature_card_in_your_graveyard())],
        spend_only_mana_from: None,
    })
    .with_keywords(&[Keyword::Flying])
}
