use crate::helpers::*;
use crate::ids::LASHWHIP_PREDATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Lashwhip Predator: This spell costs {2} less to cast if your opponents control three or more creatures.
// Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LASHWHIP_PREDATOR,
        "Lashwhip Predator",
        "{4}{G}{G}",
        &["Plant", "Beast"],
        5,
        7,
    )
    .with_ability(Ability::CostsLess {
        amount: 2,
        per: None,
        condition: Some(Condition::AmountAtLeast {
            amount: count(opponents_creatures()),
            n: 3,
        }),
    })
    .with_keywords(&[Keyword::Reach])
}
