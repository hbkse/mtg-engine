use crate::helpers::*;
use crate::ids::EXHILARATING_ELOCUTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Exhilarating Elocution: Put two +1/+1 counters on target creature you control. Other creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        EXHILARATING_ELOCUTION,
        "Exhilarating Elocution",
        "{2}{W}{B}",
    )
    .spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().other_than_target(0)),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ]),
    )
}
