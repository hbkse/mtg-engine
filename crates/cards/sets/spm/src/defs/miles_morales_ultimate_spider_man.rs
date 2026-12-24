use crate::helpers::*;
use crate::ids::MILES_MORALES_ULTIMATE_SPIDER_MAN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Miles Morales: When Miles Morales enters, put a +1/+1 counter on each of up to two target creatures.
// {3}{R}{G}{W}: Transform Miles Morales. Activate only as a sorcery.
// // Ultimate Spider-Man: First strike, haste
// Camouflage — {2}: Put a +1/+1 counter on Ultimate Spider-Man. He gains hexproof and becomes colorless until end of turn.
// Whenever you attack, double the number of each kind of counter on each Spider and legendary creature you control.
// (Camouflage is an ability word, rule 207.2c.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        MILES_MORALES_ULTIMATE_SPIDER_MAN,
        "Miles Morales",
        "{1}{G}",
        &["Human", "Citizen", "Hero"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("When Miles Morales enters, put a +1/+1 counter on each of up to two target creatures."),
    )
    .with_ability(transform_ability(
        "{3}{R}{G}{W}",
        "{3}{R}{G}{W}: Transform Miles Morales. Activate only as a sorcery.",
    ))
    .with_modal_back_face(
        CardDefinition::creature(
            MILES_MORALES_ULTIMATE_SPIDER_MAN,
            "Ultimate Spider-Man",
            "{3}{R}{G}{W}",
            &["Spider", "Human", "Hero"],
            4,
            3,
        )
        .legendary()
        .with_keywords(&[FirstStrike, Haste])
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::seq(vec![
                    Effect::plus_one_counters_on_self(1),
                    Effect::gain_keyword(Objects::This, Hexproof),
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_colors: Some(vec![]),
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("Camouflage — {2}: Put a +1/+1 counter on Ultimate Spider-Man. He gains hexproof and becomes colorless until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::DoubleCounters {
                    on: Objects::Matching(ObjectFilter::creature().you_control().any_of(vec![
                        any().subtype("Spider"),
                        any().supertype(Supertype::Legendary),
                    ])),
                    counter: None,
                },
            )
            .with_text("Whenever you attack, double the number of each kind of counter on each Spider and legendary creature you control."),
        ),
    )
}
