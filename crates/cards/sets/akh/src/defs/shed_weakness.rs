use crate::ids::SHED_WEAKNESS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Shed Weakness: Target creature gets +2/+2 until end of turn. You may remove a -1/-1 counter from it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHED_WEAKNESS, "Shed Weakness", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::Optional {
                effect: Box::new(Effect::RemoveCounters {
                    from: Objects::Target(0),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                }),
            },
        ]),
    )
}
