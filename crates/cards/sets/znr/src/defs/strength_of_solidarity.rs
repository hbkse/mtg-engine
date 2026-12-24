use crate::helpers::*;
use crate::ids::STRENGTH_OF_SOLIDARITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Strength of Solidarity: Choose target creature you control. Put a +1/+1 counter on it for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRENGTH_OF_SOLIDARITY, "Strength of Solidarity", "{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::PutCounters {
            on: Objects::Target(0),
            counter: CounterKind::PlusOnePlusOne,
            count: party_size(),
        },
    )
}
