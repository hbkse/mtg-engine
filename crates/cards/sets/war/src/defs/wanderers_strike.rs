use crate::ids::WANDERERS_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wanderer's Strike: Exile target creature, then proliferate.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WANDERERS_STRIKE, "Wanderer's Strike", "{4}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::Proliferate]),
    )
}
