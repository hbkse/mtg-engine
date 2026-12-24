use crate::helpers::*;
use crate::ids::INVASION_OF_MURAGANDA_PRIMORDIAL_PLASM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Invasion of Muraganda: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, put a +1/+1 counter on target creature you control. Then that creature fights up to one target creature you don't control.
// // Primordial Plasm: At the beginning of combat on your turn, another target creature gets +2/+2 and loses all abilities until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_MURAGANDA_PRIMORDIAL_PLASM,
        "Invasion of Muraganda",
        "{4}{G}",
        &["Siege"],
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature().opponent_controls().optional(),
            ],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ]),
        )
        .with_text("When this Siege enters, put a +1/+1 counter on target creature you control. Then that creature fights up to one target creature you don't control."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_MURAGANDA_PRIMORDIAL_PLASM,
            "Primordial Plasm",
            "",
            &["Ooze"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().other()],
                Effect::seq(vec![
                    Effect::pump(0, 2, 2),
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_all_abilities: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("At the beginning of combat on your turn, another target creature gets +2/+2 and loses all abilities until end of turn."),
        ),
    )
}
