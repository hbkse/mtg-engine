use crate::ids::DRAGONSCALE_BOON;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Dragonscale Boon: Put two +1/+1 counters on target creature and untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAGONSCALE_BOON, "Dragonscale Boon", "{3}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
