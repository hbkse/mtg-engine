use crate::helpers::*;
use crate::ids::FESTERING_MUMMY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Festering Mummy: When this creature dies, you may put a -1/-1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FESTERING_MUMMY, "Festering Mummy", "{B}", &["Zombie"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(put_counters(
                        Objects::Target(0),
                        CounterKind::MinusOneMinusOne,
                        1,
                    )),
                },
            )
            .with_text("When this creature dies, you may put a -1/-1 counter on target creature."),
        )
}
