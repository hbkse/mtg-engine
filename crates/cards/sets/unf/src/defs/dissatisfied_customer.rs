use crate::helpers::*;
use crate::ids::DISSATISFIED_CUSTOMER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Dissatisfied Customer: Flying, haste
// When this creature enters, roll a six-sided die. If the result is 3 or less, you lose that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DISSATISFIED_CUSTOMER, "Dissatisfied Customer", "{2}{B}", &["Vampire", "Guest"], 2, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::roll_die(6, vec![]).named("result"),
                    Effect::when(
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: Amount::named("result"),
                            n: 4,
                        })),
                        Effect::LoseLife {
                            player: PlayerRef::Controller,
                            amount: Amount::named("result"),
                        },
                    ),
                ]),
            )
            .with_text("When this creature enters, roll a six-sided die. If the result is 3 or less, you lose that much life."),
        )
}
