use crate::helpers::*;
use crate::ids::JENSON_CARTHALION_DRUID_EXILE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Jenson Carthalion, Druid Exile: Whenever you cast a multicolored spell, scry 1. If that spell was all colors, create a 4/4 white Angel creature token with flying and vigilance.
// {5}, {T}: Add {W}{U}{B}{R}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JENSON_CARTHALION_DRUID_EXILE,
        "Jenson Carthalion, Druid Exile",
        "{G}{W}",
        &["Human", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
            vec![],
            Effect::seq(vec![
                Effect::scry(1),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ColorCount,
                        },
                        n: 5,
                    },
                    Effect::create_tokens(
                        token("dmu", token_ids::ANGEL_4_4_WHITE_FLYING_VIGILANCE),
                        1,
                    ),
                ),
            ]),
        )
        .with_text("Whenever you cast a multicolored spell, scry 1. If that spell was all colors, create a 4/4 white Angel creature token with flying and vigilance."),
    )
    .with_ability(mana_ability(
        vec![mana("{5}"), Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::White,
            ManaType::Blue,
            ManaType::Black,
            ManaType::Red,
            ManaType::Green,
        ])),
    ))
}
