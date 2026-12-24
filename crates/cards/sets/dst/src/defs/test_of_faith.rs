use crate::ids::TEST_OF_FAITH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Test of Faith: Prevent the next 3 damage that would be dealt to target creature this turn. For each 1 damage prevented this way, put a +1/+1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEST_OF_FAITH, "Test of Faith", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        DamageShield::to(DamageTo::Target(0))
            .next(Amount::Fixed(3))
            .then(Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            })
            .effect(),
    )
}
