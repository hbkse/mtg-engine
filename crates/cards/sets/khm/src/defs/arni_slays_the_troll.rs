use crate::helpers::*;
use crate::ids::ARNI_SLAYS_THE_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Arni Slays the Troll: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Target creature you control fights up to one target creature you don't control.
// II — Add {R}. Put two +1/+1 counters on up to one target creature you control.
// III — You gain life equal to the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ARNI_SLAYS_THE_TROLL, "Arni Slays the Troll", "{R}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![
                    TargetSpec::object(creatures_you_control()),
                    TargetSpec::object(opponents_creature()).optional(),
                ],
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            )
            .with_text("I — Target creature you control fights up to one target creature you don't control."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::object(creatures_you_control()).optional()],
                Effect::seq(vec![
                    Effect::add_mana(ManaType::Red),
                    put_counters(
                        Objects::Target(0),
                        mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                        2,
                    ),
                ]),
            )
            .with_text("II — Add {R}. Put two +1/+1 counters on up to one target creature you control."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::GreatestPower,
                    },
                },
            )
            .with_text("III — You gain life equal to the greatest power among creatures you control."),
        )
}
