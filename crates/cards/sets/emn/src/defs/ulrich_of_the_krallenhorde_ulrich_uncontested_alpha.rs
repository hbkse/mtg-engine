use crate::helpers::*;
use crate::ids::ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Ulrich of the Krallenhorde: Whenever this creature enters or transforms into Ulrich of the Krallenhorde, target creature gets +4/+4 until end of turn.
// At the beginning of each upkeep, if no spells were cast last turn, transform Ulrich of the Krallenhorde.
// // Ulrich, Uncontested Alpha: Whenever this creature transforms into Ulrich, Uncontested Alpha, you may have it fight target non-Werewolf creature you don't control.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform Ulrich.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA,
        "Ulrich of the Krallenhorde",
        "{3}{R}{G}",
        &["Human", "Werewolf"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::transforms_into_this()]),
            vec![TargetSpec::creature()],
            Effect::pump(0, 4, 4),
        )
        .with_text("Whenever this creature enters or transforms into Ulrich of the Krallenhorde, target creature gets +4/+4 until end of turn."),
    )
    .with_ability(
        werewolf_transform_front()
            .with_text("At the beginning of each upkeep, if no spells were cast last turn, transform Ulrich of the Krallenhorde."),
    )
    .with_back_face(
        CardDefinition::creature(
            ULRICH_OF_THE_KRALLENHORDE_ULRICH_UNCONTESTED_ALPHA,
            "Ulrich, Uncontested Alpha",
            "",
            &["Werewolf"],
            6,
            6,
        )
        .with_color_indicator(&[Color::Red, Color::Green])
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![TargetSpec::object(
                    opponents_creature().not_subtype("Werewolf"),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::Fight {
                        a: Objects::This,
                        b: Objects::Target(0),
                    }),
                },
            )
            .with_text("Whenever this creature transforms into Ulrich, Uncontested Alpha, you may have it fight target non-Werewolf creature you don't control."),
        )
        .with_ability(
            werewolf_transform_back()
                .with_text("At the beginning of each upkeep, if a player cast two or more spells last turn, transform Ulrich."),
        ),
    )
}
