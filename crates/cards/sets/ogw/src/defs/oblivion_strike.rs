use crate::ids::OBLIVION_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Oblivion Strike: Devoid (This card has no color.)
// Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OBLIVION_STRIKE, "Oblivion Strike", "{3}{B}")
        .devoid()
        .spell(
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
}
