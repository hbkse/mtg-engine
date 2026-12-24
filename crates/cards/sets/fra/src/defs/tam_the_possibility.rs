use crate::helpers::*;
use crate::ids::TAM_THE_POSSIBILITY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tam, the Possibility: Planeswalker spells you cast cost {1} less to cast. {W}{U}{B}{R}{G}, {T}: Proliferate X times, where X is the number of planeswalker types among planeswalkers you control. (To proliferate, choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAM_THE_POSSIBILITY,
        "Tam, the Possibility",
        "{1}{G}{U}",
        &["Gorgon", "Wizard"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Planeswalker),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}"), Cost::Tap],
            vec![],
            // Rule 205.3j: planeswalker types are planeswalkers'
            // subtypes.
            Effect::Repeat {
                times: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Planeswalker)
                            .you_control(),
                    ),
                    what: Aggregate::DistinctSubtypes(CardType::Planeswalker),
                },
                effect: Box::new(Effect::Proliferate),
            },
        )
        .with_text("{W}{U}{B}{R}{G}, {T}: Proliferate X times, where X is the number of planeswalker types among planeswalkers you control."),
    )
}
