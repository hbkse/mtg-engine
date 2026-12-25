use crate::helpers::*;
use crate::ids::CELEBR_8000;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::turn::Step;

// Celebr-8000: At the beginning of combat on your turn, roll two six-sided dice. For each result of 1, this creature gets +1/+1 until end of turn. For each other result, it gains the indicated ability until end of turn. If you rolled doubles, it also gains double strike until end of turn.
// • 2 — menace
// • 3 — vigilance
// • 4 — lifelink
// • 5 — flying
// • 6 — indestructible
pub fn card() -> CardDefinition {
    let results = |n: i32| {
        Amount::dice_rolled(vec![
            EventPredicate::AmountAtLeast(n),
            EventPredicate::AmountAtMost(n),
        ])
    };
    let on = |n: i32, keyword: Keyword| {
        Effect::when(
            Condition::AmountAtLeast {
                amount: results(n),
                n: 1,
            },
            Effect::gain_keyword(Objects::This, keyword),
        )
    };
    CardDefinition::creature(CELEBR_8000, "Celebr-8000", "{5}", &["Clown", "Robot"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::roll_dice(Amount::Fixed(2), 6),
                    Effect::Pump {
                        what: Objects::This,
                        power: results(1),
                        toughness: results(1),
                    },
                    on(2, Keyword::Menace),
                    on(3, Keyword::Vigilance),
                    on(4, Keyword::Lifelink),
                    on(5, Keyword::Flying),
                    on(6, Keyword::Indestructible),
                    // Rule 706.5.
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::different_results(),
                            n: 1,
                        },
                        Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
                    ),
                ]),
            )
            .with_text("At the beginning of combat on your turn, roll two six-sided dice. For each result of 1, this creature gets +1/+1 until end of turn. For each other result, it gains the indicated ability until end of turn. If you rolled doubles, it also gains double strike until end of turn.\n• 2 — menace\n• 3 — vigilance\n• 4 — lifelink\n• 5 — flying\n• 6 — indestructible"),
        )
}
