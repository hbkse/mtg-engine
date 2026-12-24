use crate::helpers::*;
use crate::ids::TEMPER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Temper: Prevent the next X damage that would be dealt to target creature this turn. For each 1 damage prevented this way, put a +1/+1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEMPER, "Temper", "{X}{1}{W}").spell(
        vec![TargetSpec::creature()],
        DamageShield::to(DamageTo::Target(0))
            .next(Amount::X)
            .then(Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            })
            .effect(),
    )
}
