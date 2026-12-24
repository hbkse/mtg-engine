use crate::helpers::*;
use crate::ids::SHARP_EYED_ROOKIE;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};

// Sharp-Eyed Rookie: Vigilance
// Whenever a creature you control enters, if its power is greater than this creature's power or its toughness is greater than this creature's toughness, put a +1/+1 counter on this creature and investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    let greater = |what: Quantity| Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::Quantity {
                of: Objects::Triggering,
                what: what.clone(),
            }),
            Box::new(Amount::Quantity {
                of: Objects::This,
                what,
            }),
        ),
        n: 1,
    };
    CardDefinition::creature(
        SHARP_EYED_ROOKIE,
        "Sharp-Eyed Rookie",
        "{1}{G}",
        &["Human", "Detective"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::enters(creatures_you_control()),
            Condition::Any(vec![greater(Quantity::Power), greater(Quantity::Toughness)]),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::investigate(),
            ]),
        )
        .with_text("Whenever a creature you control enters, if its power is greater than this creature's power or its toughness is greater than this creature's toughness, put a +1/+1 counter on this creature and investigate."),
    )
}
