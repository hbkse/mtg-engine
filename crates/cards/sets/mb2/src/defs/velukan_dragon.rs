use crate::ids::VELUKAN_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Velukan Dragon: Flying
// Whenever this creature attacks or blocks, roll a six-sided die. This creature gets +X/+0 until end of turn, where X is the result minus 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VELUKAN_DRAGON,
        "Velukan Dragon",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::attacks(ObjectFilter::attached_self()),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::seq(vec![
                Effect::roll_die(6, vec![]).named("result"),
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Minus(Box::new(Amount::named("result")), Box::new(Amount::Fixed(1))),
                    toughness: Amount::Fixed(0),
                },
            ]),
        )
        .with_text("Whenever this creature attacks or blocks, roll a six-sided die. This creature gets +X/+0 until end of turn, where X is the result minus 1."),
    )
}
