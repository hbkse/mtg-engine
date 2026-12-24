use crate::helpers::*;
use crate::ids::MISGUIDED_RAGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Misguided Rage: Target player sacrifices a permanent of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MISGUIDED_RAGE, "Misguided Rage", "{2}{R}").spell(
        vec![TargetSpec::player()],
        sacrifices(PlayerRef::Target(0), ObjectFilter::permanent(), 1),
    )
}
