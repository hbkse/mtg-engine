use crate::helpers::*;
use crate::ids::KIANNE_CORRUPTED_MEMORY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Kianne, Corrupted Memory: As long as Kianne's power is even, you may cast noncreature spells as though they had flash.
// As long as Kianne's power is odd, you may cast creature spells as though they had flash.
// Whenever you draw a card, put a +1/+1 counter on Kianne.
pub fn card() -> CardDefinition {
    let odd = || {
        Condition::AmountIsOdd(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        })
    };
    CardDefinition::creature(
        KIANNE_CORRUPTED_MEMORY,
        "Kianne, Corrupted Memory",
        "{2}{G}{U}",
        &["Illusion"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(odd())),
        StaticAbility::CastAsThoughFlash {
            spells: noncreature_spell(),
        },
    ))
    .with_ability(Ability::as_long_as(
        odd(),
        StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on Kianne."),
    )
}
