use crate::helpers::*;
use crate::ids::SOULSTINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Soulstinger: When this creature enters, put two -1/-1 counters on target creature you control.
// When this creature dies, you may put a -1/-1 counter on target creature for each -1/-1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOULSTINGER, "Soulstinger", "{3}{B}", &["Scorpion", "Demon"], 4, 5).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 2),
        )
        .with_text("When this creature enters, put two -1/-1 counters on target creature you control."),
    ).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::MinusOneMinusOne),
                    },
                }),
            },
        )
        .with_text("When this creature dies, you may put a -1/-1 counter on target creature for each -1/-1 counter on this creature."),
    )
}
