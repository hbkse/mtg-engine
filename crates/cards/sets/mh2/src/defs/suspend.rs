use crate::ids::SUSPEND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Suspend: Exile target creature and put two time counters on it. If it doesn't have suspend, it gains suspend. (At the beginning of its owner's upkeep, they remove a time counter. When the last is removed, they may play it without paying its mana cost. If it's a creature, it has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUSPEND, "Suspend", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutCounters {
                on: Objects::named("exiled"),
                counter: CounterKind::time(),
                count: Amount::Fixed(2),
            },
            Effect::gain_suspend(Objects::named("exiled")),
        ]),
    )
}
