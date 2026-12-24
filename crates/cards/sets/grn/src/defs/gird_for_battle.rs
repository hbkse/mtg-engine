use crate::helpers::*;
use crate::ids::GIRD_FOR_BATTLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Gird for Battle: Put a +1/+1 counter on each of up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GIRD_FOR_BATTLE, "Gird for Battle", "{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        plus_one_counter(Objects::EachTarget),
    )
}
