use crate::helpers::*;
use crate::ids::HERBOLOGY_INSTRUCTOR_MALADY_INVOKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Herbology Instructor: When this creature enters, you gain 3 life.
// {6}{B/P}: Transform this creature. Activate only as a sorcery. ({B/P} can be paid with either {B} or 2 life.)
// // Malady Invoker: When this creature transforms into Malady Invoker, target creature an opponent controls gets -0/-X until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERBOLOGY_INSTRUCTOR_MALADY_INVOKER,
        "Herbology Instructor",
        "{1}{G}",
        &["Treefolk", "Druid"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .with_ability(transform_ability(
        "{6}{B/P}",
        "{6}{B/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            HERBOLOGY_INSTRUCTOR_MALADY_INVOKER,
            "Malady Invoker",
            "",
            &["Phyrexian", "Treefolk"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Green, Color::Black])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Fixed(0),
                    toughness: Amount::Scaled(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                        -1,
                    ),
                },
            )
            .with_text("When this creature transforms into Malady Invoker, target creature an opponent controls gets -0/-X until end of turn, where X is this creature's power."),
        ),
    )
}
