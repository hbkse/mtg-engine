use crate::ids::SCALE_BLESSING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Scale Blessing: Bolster 1, then put a +1/+1 counter on each creature you control with a +1/+1 counter on it. (To bolster 1, choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCALE_BLESSING, "Scale Blessing", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::bolster(Amount::Fixed(1)),
            Effect::PutCounters {
                on: Objects::Matching(
                    ObjectFilter::creature()
                        .you_control()
                        .with_counter(CounterKind::PlusOnePlusOne),
                ),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    )
}
