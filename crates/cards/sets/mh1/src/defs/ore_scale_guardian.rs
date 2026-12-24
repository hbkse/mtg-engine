use crate::helpers::*;
use crate::ids::ORE_SCALE_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Ore-Scale Guardian: This spell costs {1} less to cast for each land card in your graveyard.
// Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORE_SCALE_GUARDIAN,
        "Ore-Scale Guardian",
        "{5}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Land)
                .you_control(),
        ),
        condition: None,
    })
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
}
