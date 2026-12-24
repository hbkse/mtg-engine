use crate::helpers::*;
use crate::ids::BASRIS_SOLIDARITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Basri's Solidarity: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BASRIS_SOLIDARITY, "Basri's Solidarity", "{1}{W}").spell(
        vec![],
        plus_one_counter_on(Objects::Matching(creatures_you_control())),
    )
}
