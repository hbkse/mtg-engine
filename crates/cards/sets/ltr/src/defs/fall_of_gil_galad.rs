use crate::helpers::*;
use crate::ids::FALL_OF_GIL_GALAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Fall of Gil-galad: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Scry 2.
// II — Put two +1/+1 counters on target creature you control.
// III — Until end of turn, target creature you control gains "When this creature dies, draw two cards." Then that creature fights up to one other target creature.
pub fn card() -> CardDefinition {
    CardDefinition::saga(FALL_OF_GIL_GALAD, "Fall of Gil-galad", "{1}{G}")
        .with_ability(Ability::chapter(&[1], vec![], Effect::scry(2)).with_text("I — Scry 2."))
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::creature().you_control()],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
            )
            .with_text("II — Put two +1/+1 counters on target creature you control."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                // The second target is another creature (115.3).
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::creature().optional(),
                ],
                Effect::seq(vec![
                    Effect::gain_ability(
                        Objects::Target(0),
                        Ability::when_dies(Effect::draw(2))
                            .with_text("When this creature dies, draw two cards."),
                    ),
                    Effect::Fight {
                        a: Objects::Target(0),
                        b: Objects::Target(1),
                    },
                ]),
            )
            .with_text("III — Until end of turn, target creature you control gains \"When this creature dies, draw two cards.\" Then that creature fights up to one other target creature."),
        )
}
