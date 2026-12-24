use crate::helpers::*;
use crate::ids::SEWER_CROCODILE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sewer Crocodile: {3}{U}: This creature can't be blocked this turn. This ability costs {3} less to activate if there are five or more mana values among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEWER_CROCODILE,
        "Sewer Crocodile",
        "{5}{U}",
        &["Crocodile"],
        4,
        6,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(Amount::IfElse {
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
                        what: Aggregate::DistinctManaValues,
                    },
                    n: 5,
                }),
                then: Box::new(Amount::Fixed(3)),
                otherwise: Box::new(Amount::Fixed(0)),
            }),
            ..ActivatedAbility::new(
                vec![mana("{3}{U}")],
                vec![],
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            )
        })
        .with_text("{3}{U}: This creature can't be blocked this turn. This ability costs {3} less to activate if there are five or more mana values among cards in your graveyard."),
    )
}
