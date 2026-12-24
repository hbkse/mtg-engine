use crate::ids::DEFEAT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Defeat: Destroy target creature with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEFEAT, "Defeat", "{1}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
        Effect::Destroy(Objects::Target(0)),
    )
}
