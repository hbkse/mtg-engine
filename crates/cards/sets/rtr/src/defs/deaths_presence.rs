use crate::helpers::*;
use crate::ids::DEATHS_PRESENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Death's Presence: Whenever a creature you control dies, put X +1/+1 counters on target creature you control, where X is the power of the creature that died.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEATHS_PRESENCE, "Death's Presence", "{5}{G}").with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control()),
            vec![TargetSpec::creature().you_control()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever a creature you control dies, put X +1/+1 counters on target creature you control, where X is the power of the creature that died."),
    )
}
