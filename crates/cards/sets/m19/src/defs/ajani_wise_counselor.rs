use crate::helpers::*;
use crate::ids::AJANI_WISE_COUNSELOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ajani, Wise Counselor: +2: You gain 1 life for each creature you control.
// −3: Creatures you control get +2/+2 until end of turn.
// −9: Put X +1/+1 counters on target creature, where X is your life total.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        AJANI_WISE_COUNSELOR,
        "Ajani, Wise Counselor",
        "{3}{W}{W}",
        "Ajani",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(creatures_you_control()),
            },
        )
        .with_text("+2: You gain 1 life for each creature you control."),
    )
    .with_ability(
        Ability::loyalty(-3, vec![], pump_team(2, 2))
            .with_text("−3: Creatures you control get +2/+2 until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::LifeOf(PlayerRef::Controller),
            },
        )
        .with_text("−9: Put X +1/+1 counters on target creature, where X is your life total."),
    )
}
