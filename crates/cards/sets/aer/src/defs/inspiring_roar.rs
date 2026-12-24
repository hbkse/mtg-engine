use crate::helpers::*;
use crate::ids::INSPIRING_ROAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Inspiring Roar: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSPIRING_ROAR, "Inspiring Roar", "{3}{W}").spell(
        vec![],
        plus_one_counter_on(Objects::Matching(creatures_you_control())),
    )
}
