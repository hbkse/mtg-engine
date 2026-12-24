use crate::helpers::*;
use crate::ids::ORYSA_TIDE_CHOREOGRAPHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};

// Orysa, Tide Choreographer: This spell costs {3} less to cast if creatures you control have total toughness 10 or greater.
// When Orysa enters, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORYSA_TIDE_CHOREOGRAPHER,
        "Orysa, Tide Choreographer",
        "{4}{U}",
        &["Merfolk", "Bard"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 3,
        per: None,
        condition: Some(Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::TotalToughness,
            },
            n: 10,
        }),
    })
    .with_ability(
        Ability::when_enters(Effect::draw(2)).with_text("When Orysa enters, draw two cards."),
    )
}
