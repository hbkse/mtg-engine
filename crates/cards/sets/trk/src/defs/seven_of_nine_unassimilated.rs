use crate::helpers::*;
use crate::ids::SEVEN_OF_NINE_UNASSIMILATED;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Seven of Nine, Unassimilated: At the beginning of your first main phase, draw a card. Then discard a card unless you control five or more differently named lands.
// {6}{U}: Seven of Nine's base power and toughness become 7/9. Activate only if you control seven or more differently named lands.
pub fn card() -> CardDefinition {
    let names = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::DistinctNames,
    };
    CardDefinition::creature(
        SEVEN_OF_NINE_UNASSIMILATED,
        "Seven of Nine, Unassimilated",
        "{1}{U}",
        &["Human", "Officer"],
        0,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: names(),
                        n: 5,
                    },
                    Effect::seq(vec![]),
                    discard(1),
                ),
            ]),
        )
        .with_text("At the beginning of your first main phase, draw a card. Then discard a card unless you control five or more differently named lands."),
    )
    .with_ability(
        activated(
            vec![mana("{6}{U}")],
            vec![],
            Effect::set_base_power_toughness(
                Objects::This,
                Amount::Fixed(7),
                Amount::Fixed(9),
                false,
            ),
            false,
            false,
            Some(Condition::AmountAtLeast {
                amount: names(),
                n: 7,
            }),
        )
        .with_text("{6}{U}: Seven of Nine's base power and toughness become 7/9. Activate only if you control seven or more differently named lands."),
    )
}
