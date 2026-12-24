use crate::ids::BRACE_FOR_IMPACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brace for Impact: Prevent all damage that would be dealt to target multicolored creature this turn. For each 1 damage prevented this way, put a +1/+1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRACE_FOR_IMPACT, "Brace for Impact", "{4}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().multicolored())],
        DamageShield::to(DamageTo::Target(0))
            .then(Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            })
            .effect(),
    )
}
